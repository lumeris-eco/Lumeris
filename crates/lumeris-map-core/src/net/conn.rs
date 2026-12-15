//! Connection task: key exchange, writer task, packets of one session handled strictly in arrival order, one
//! step each; on EOF, error or kick the disconnect sequence runs in one step.

use std::net::SocketAddr;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use futures::FutureExt;
use lumeris_lib::Packet;
use lumeris_lib::frame::Prefix;
use lumeris_lib::net::PacketReader;
use lumeris_lib::outbound::Outbound;
use tokio::net::TcpStream;
use tokio::sync::Notify;

use crate::ids::SessionId;
use crate::net::dispatch::{Route, route};
use crate::net::writer;
use crate::extras::packet_tap;
use crate::server::{Server, StepKind};
use crate::session::{Session, SessionState};
use crate::world::World;

/// Outbound queue cap per session: a full queue kicks the session.
pub const OUTBOUND_CAP: usize = 8192;

/// Registers a new session; ids are handed out in accept order.
pub fn add_session(w: &mut World, out: Outbound, kick: Arc<Notify>, peer: Option<SocketAddr>) -> SessionId {
    let sid = SessionId(w.next_session);
    w.next_session += 1;
    w.sessions.insert(sid, Session::new(out, kick, peer));
    sid
}

/// Runs one client connection: key exchange, then the read loop until EOF, error, kick or the pre-login deadline.
pub async fn run(srv: Arc<Server>, mut sock: TcpStream, peer: SocketAddr) {
    let cipher = match lumeris_lib::net::accept(&mut sock).await {
        Ok(c) => c,
        Err(e) => return tracing::debug!("{peer}: key exchange: {e}"),
    };
    let (r, wr) = sock.into_split();
    let kick = Arc::new(Notify::new());
    let (out, rx) = Outbound::channel(OUTBOUND_CAP, kick.clone());
    let sid = srv.step(StepKind::Async, |w| add_session(w, out, kick.clone(), Some(peer)));
    let mut writer = tokio::spawn(writer::run(wr, cipher.clone(), rx, sid));
    let mut reader = PacketReader::new(r, cipher, Prefix::U16);
    let pre_auth = tokio::time::sleep(PRE_AUTH_DEADLINE);
    tokio::pin!(pre_auth);
    let mut authed = false;
    let mut budget = PacketBudget::new(tokio::time::Instant::now());
    loop {
        let pkt = tokio::select! {
            // security: a connection that has not logged in by the deadline is closed, so idle sockets cannot pile up
            _ = &mut pre_auth, if !authed => {
                authed = srv.step(StepKind::Async, |w| w.sessions.get(&sid).is_some_and(|s| s.state != SessionState::Login));
                if authed { continue } else { break }
            }
            p = reader.next() => match p {
                Ok(Some(p)) => p,
                Ok(None) => break,
                Err(e) => {
                    tracing::debug!("{sid:?} read: {e}");
                    break;
                }
            },
            _ = kick.notified() => break,
        };
        if budget.take(tokio::time::Instant::now()) {
            handle_packet(&srv, sid, pkt).await;
        }
    }
    // a kick from another step (dup login, shutdown) already ran the sequence and removed the session
    srv.step(StepKind::Async, |w| crate::core::disconnect::logout(w, sid));
    // a peer that stopped reading leaves the writer blocked in write_all forever, holding the socket and its queue
    if tokio::time::timeout(WRITER_FLUSH, &mut writer).await.is_err() {
        writer.abort();
    }
}

/// security: a per-connection token bucket. Every packet is one world step under the single lock, and one 1 MB frame
/// holds tens of thousands of them; packets past the budget are dropped. It also caps how fast one client can fill
/// another's queue through invites or broadcasts (the full-queue kick still applies).
pub struct PacketBudget {
    tokens: f64,
    at: tokio::time::Instant,
}

impl PacketBudget {
    /// Sustained packets per second.
    pub const RATE: f64 = 200.0;
    /// Burst allowance (login burst, a frame carrying many packets).
    pub const BURST: f64 = 1000.0;

    pub fn new(now: tokio::time::Instant) -> Self {
        Self { tokens: Self::BURST, at: now }
    }

    /// Whether the packet arriving at `now` may run.
    pub fn take(&mut self, now: tokio::time::Instant) -> bool {
        let dt = now.saturating_duration_since(self.at).as_secs_f64();
        self.at = now;
        self.tokens = (self.tokens + dt * Self::RATE).min(Self::BURST);
        if self.tokens < 1.0 {
            return false;
        }
        self.tokens -= 1.0;
        true
    }
}

/// How long a connection may stay before LOGIN succeeds.
const PRE_AUTH_DEADLINE: std::time::Duration = std::time::Duration::from_secs(60);

/// How long the writer may keep flushing after the disconnect sequence.
const WRITER_FLUSH: std::time::Duration = std::time::Duration::from_secs(5);

/// One packet of one session: route, gate, then one step (sync) or the async handler, which
/// finishes before the session's next packet.
pub async fn handle_packet(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) {
    let Some(op) = data.get(..2).map(|b| u16::from_be_bytes([b[0], b[1]])) else { return };
    if let Some(t) = packet_tap::tap() {
        (t.recv)(sid, op, &data);
    }
    tracing::trace!("{sid:?} recv 0x{op:04X} {:02X?}", data);
    let Some((gate, r)) = route(op) else {
        return tracing::debug!("Unknown Packet:0x{op:04X} {:02X?}", data);
    };
    let allowed = |w: &World| w.sessions.get(&sid).is_some_and(|s| gate.allows(s));
    match r {
        Route::NoOp => {}
        Route::Sync(h) => srv.step(StepKind::Packet(op), |w| {
            if !allowed(w) {
                return tracing::debug!("{sid:?}: 0x{op:04X} dropped by the session gate");
            }
            let mut p = Packet::from_data(data);
            match std::panic::catch_unwind(AssertUnwindSafe(|| h(w, sid, &mut p))) {
                Ok(Ok(())) => {}
                Ok(Err(e)) => tracing::debug!("{sid:?}: 0x{op:04X}: {e}"),
                Err(_) => tracing::error!("{sid:?}: 0x{op:04X} handler panicked"),
            }
        }),
        Route::Async(h) => {
            if !srv.step(StepKind::Packet(op), |w| allowed(w)) {
                return tracing::debug!("{sid:?}: 0x{op:04X} dropped by the session gate");
            }
            if AssertUnwindSafe(h(srv, sid, data)).catch_unwind().await.is_err() {
                tracing::error!("{sid:?}: 0x{op:04X} handler panicked");
            }
        }
    }
}
