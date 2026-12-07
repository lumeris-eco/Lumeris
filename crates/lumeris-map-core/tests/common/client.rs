//! `TestClient`: the real game-client protocol (key exchange, AES framing, u16 prefix) plus a small expectation DSL:
//! `expect`, `expect_seq`, `expect_none_for`, `ignore`, goldens with id capture.

use std::collections::{HashMap, HashSet};
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use lumeris_lib::frame::Prefix;
use lumeris_lib::net::{self, PacketReader, PacketWriter};
use lumeris_map_core::testkit::op;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::TcpStream;
use tokio::time::timeout;

/// How long an `expect` waits for the next packet.
pub const WAIT: Duration = Duration::from_secs(5);

pub struct TestClient {
    r: PacketReader<OwnedReadHalf>,
    w: PacketWriter<OwnedWriteHalf>,
    ignored: HashSet<u16>,
    /// Ids captured by `$NAME` placeholders of `expect_bytes` goldens.
    pub ids: HashMap<String, Vec<u8>>,
}

impl TestClient {
    /// TCP connect and the client side of the key exchange.
    pub async fn connect(addr: SocketAddr) -> io::Result<Self> {
        let mut s = TcpStream::connect(addr).await?;
        let c = timeout(WAIT, net::connect(&mut s))
            .await
            .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
        let (r, w) = s.into_split();
        Ok(Self {
            r: PacketReader::new(r, c.clone(), Prefix::U16),
            w: PacketWriter::new(w, c, Prefix::U16),
            ignored: HashSet::new(),
            ids: HashMap::new(),
        })
    }

    /// Sends one packet (opcode + body).
    pub async fn send(&mut self, p: &[u8]) {
        self.w.send(p).await.expect("send to map server");
    }

    /// Skips these opcodes from now on (chatty packets such as HP regen).
    pub fn ignore(&mut self, ops: &[u16]) {
        self.ignored.extend(ops);
    }

    /// The next packet that is not ignored; `None` on EOF. Panics after `WAIT` or on a read error.
    pub async fn next(&mut self) -> Option<Vec<u8>> {
        loop {
            let p = timeout(WAIT, self.r.next())
                .await
                .expect("timeout waiting for a packet")
                .expect("read error")?;
            if !self.ignored.contains(&op(&p)) {
                return Some(p);
            }
        }
    }

    pub async fn expect(&mut self, want: u16) -> Vec<u8> {
        let p = self
            .next()
            .await
            .unwrap_or_else(|| panic!("EOF, expected {want:04X}"));
        assert_eq!(op(&p), want, "expected {want:04X}, got {:02X?}", p);
        p
    }

    pub async fn expect_seq(&mut self, ops: &[u16]) -> Vec<Vec<u8>> {
        let mut v = Vec::with_capacity(ops.len());
        for &o in ops {
            v.push(self.expect(o).await);
        }
        v
    }

    /// The next packet must match `golden` (see `match_golden`); its opcode comes from the golden.
    pub async fn expect_bytes(&mut self, golden: &str) -> Vec<u8> {
        let p = self.next().await.expect("EOF, expected a golden packet");
        if let Err(e) = match_golden(&mut self.ids, golden, &p) {
            panic!("{e}");
        }
        p
    }

    /// No packet (other than ignored ones) for `ms`.
    pub async fn expect_none_for(&mut self, ms: u64) {
        let end = tokio::time::Instant::now() + Duration::from_millis(ms);
        loop {
            match tokio::time::timeout_at(end, self.r.next()).await {
                Err(_) => return,
                Ok(Ok(Some(p))) if self.ignored.contains(&op(&p)) => {}
                Ok(r) => panic!("expected silence, got {r:02X?}"),
            }
        }
    }

    /// Every packet (other than ignored ones) until `ms` pass without one.
    pub async fn drain_for(&mut self, ms: u64) -> Vec<Vec<u8>> {
        let mut v = Vec::new();
        while let Ok(r) = timeout(Duration::from_millis(ms), self.r.next()).await {
            match r {
                Ok(Some(p)) if self.ignored.contains(&op(&p)) => {}
                Ok(Some(p)) => v.push(p),
                _ => break,
            }
        }
        v
    }

    /// The server closed the connection.
    pub async fn expect_closed(&mut self) {
        match timeout(WAIT, self.r.next())
            .await
            .expect("timeout waiting for close")
        {
            Ok(None) | Err(_) => {}
            Ok(Some(p)) => panic!("expected close, got {p:02X?}"),
        }
    }
}

/// Compares `got` with a golden: whitespace-separated hex tokens and `$NAME` (4 bytes) or `$NAME:n` (n bytes)
/// placeholders. The first use of a name captures the bytes into `ids`, later uses must equal them.
pub fn match_golden(
    ids: &mut HashMap<String, Vec<u8>>,
    golden: &str,
    got: &[u8],
) -> Result<(), String> {
    let mut at = 0;
    for tok in golden.split_whitespace() {
        if let Some(ph) = tok.strip_prefix('$') {
            let (name, n) = match ph.split_once(':') {
                Some((name, n)) => (
                    name,
                    n.parse::<usize>()
                        .map_err(|_| format!("bad placeholder {tok}"))?,
                ),
                None => (ph, 4),
            };
            let bytes = got
                .get(at..at + n)
                .ok_or_else(|| format!("{got:02X?} too short for {tok} at {at}"))?;
            match ids.get(name) {
                Some(v) if v != bytes => {
                    return Err(format!("{tok} at {at}: {bytes:02X?} != captured {v:02X?}"));
                }
                Some(_) => {}
                None => {
                    ids.insert(name.to_owned(), bytes.to_vec());
                }
            }
            at += n;
        } else {
            let want = lumeris_map_core::testkit::hex(tok);
            if got.get(at..at + want.len()) != Some(&want[..]) {
                return Err(format!("mismatch at byte {at}: want {tok}, got {got:02X?}"));
            }
            at += want.len();
        }
    }
    if at != got.len() {
        return Err(format!("{} trailing bytes in {got:02X?}", got.len() - at));
    }
    Ok(())
}
