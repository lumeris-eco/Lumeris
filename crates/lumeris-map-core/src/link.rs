//! The map -> login link. One task owns the TCP client; the world's `link` field wraps its outbound channel so
//! replies are sent under the lock.

use std::sync::Arc;
use std::time::Duration;

use lumeris_lib::frame::Prefix;
use lumeris_lib::intern::{self, PartnerWhisperReply};
use lumeris_lib::net::{PacketReader, PacketWriter};
use tokio::net::TcpStream;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::sync::oneshot;

use crate::server::{Server, StepKind};
use crate::world::World;

/// Sender side of the link, callable under the lock. A send while the link is down logs `warn!` and drops the
/// packet.
#[derive(Default, Clone)]
pub struct LinkHandle {
    tx: Option<UnboundedSender<Vec<u8>>>,
}

impl LinkHandle {
    pub fn new(tx: UnboundedSender<Vec<u8>>) -> Self {
        Self { tx: Some(tx) }
    }

    /// False if the link is down (packet dropped).
    pub fn send(&self, pkt: Vec<u8>) -> bool {
        let ok = self.tx.as_ref().is_some_and(|t| t.send(pkt).is_ok());
        if !ok {
            tracing::warn!("login link down: packet dropped");
        }
        ok
    }

    /// Sends the partner whisper reply (0xFFF4); false if it was dropped.
    pub fn send_partner_whisper_reply(&self, char_id: u32, ok: bool, sender: &str, content: &str) -> bool {
        let r = PartnerWhisperReply { char_id, ok, sender: sender.into(), content: content.into() };
        match intern::build_partner_whisper_reply(&r) {
            Some(p) => self.send(p),
            None => {
                tracing::warn!("partner whisper reply too long: dropped");
                false
            }
        }
    }
}

/// Where the link connects and what it registers (`<loginHost>`, `<loginPort>`, `<LoginPass>`, `<Host>`, `<Port>`).
#[derive(Debug, Clone)]
pub struct LinkConfig {
    pub login_host: String,
    pub login_port: u16,
    pub password: String,
    pub host: String,
    pub port: u16,
}

impl LinkConfig {
    pub fn from_cfg() -> Self {
        let c = crate::config::cfg();
        Self {
            login_host: c.login_host.clone(),
            login_port: c.login_port,
            password: c.login_pass.clone(),
            host: c.host.clone(),
            port: c.port,
        }
    }
}

/// The login server answered `auth_ok == 0`: the process must exit.
#[derive(Debug, thiserror::Error)]
#[error("login server rejected the map server (wrong <LoginPass>?)")]
pub struct Rejected;

const BACKOFF_FIRST: Duration = Duration::from_secs(1);
const BACKOFF_MAX: Duration = Duration::from_secs(30);

/// The link task: connect, identify, reconnect forever with capped exponential backoff (1 s doubling up to 30 s,
/// reset after a session that identified). `identified` fires on the first IDENTIFIED. Returns only when rejected.
pub async fn run(srv: Arc<Server>, cfg: LinkConfig, identified: Option<oneshot::Sender<()>>) -> Rejected {
    let mut identified = identified;
    let mut wait = BACKOFF_FIRST;
    loop {
        match session(&srv, &cfg, &mut identified).await {
            Err(LinkEnd::Rejected) => return Rejected,
            Err(LinkEnd::Io(e)) => tracing::warn!("login link: {e}"),
            Ok(was_identified) => {
                tracing::warn!("login link closed");
                if was_identified {
                    wait = BACKOFF_FIRST;
                }
            }
        }
        srv.step(StepKind::Link(0), |w| w.link = LinkHandle::default());
        tokio::time::sleep(wait).await;
        wait = (wait * 2).min(BACKOFF_MAX);
    }
}

enum LinkEnd {
    Rejected,
    Io(std::io::Error),
}

impl From<std::io::Error> for LinkEnd {
    fn from(e: std::io::Error) -> Self {
        LinkEnd::Io(e)
    }
}

/// One connection; `Ok(identified)` on a clean close.
async fn session(srv: &Arc<Server>, cfg: &LinkConfig, identified: &mut Option<oneshot::Sender<()>>) -> Result<bool, LinkEnd> {
    let mut sock = TcpStream::connect((cfg.login_host.as_str(), cfg.login_port)).await?;
    let cipher = lumeris_lib::net::connect(&mut sock).await?;
    let (r, wr) = sock.into_split();
    let mut reader = PacketReader::new(r, cipher.clone(), Prefix::U16);
    let mut writer = PacketWriter::new(wr, cipher, Prefix::U16);
    let maps = srv.step(StepKind::Link(0), |w| w.hosted_maps.clone());
    // map ids go in chunks of 200, and at least one REGISTER is sent even with no maps
    let mut chunks: Vec<&[u32]> = maps.chunks(200).collect();
    if chunks.is_empty() {
        chunks.push(&[]);
    }
    for c in chunks {
        let reg = intern::Register { password: cfg.password.clone(), host: cfg.host.clone(), port: i32::from(cfg.port), maps: c.to_vec() };
        let pkt = intern::build_register(&reg).ok_or_else(|| std::io::Error::other("REGISTER string over 255 bytes"))?;
        writer.send(&pkt).await?;
    }
    writer.send(&intern::build_request_config(intern::VERSION_18)).await?;
    let (tx, mut rx) = unbounded_channel::<Vec<u8>>();
    srv.step(StepKind::Link(0), |w| w.link = LinkHandle::new(tx));
    // own task: `reader.next()` is not cancel-safe, so it must never lose a `select!` race to an outbound send
    let mut out = tokio::spawn(async move {
        while let Some(p) = rx.recv().await {
            writer.send(&p).await?;
        }
        Ok::<_, std::io::Error>(())
    });
    let mut was_identified = false;
    let end = loop {
        tokio::select! {
            p = reader.next() => match p {
                Ok(Some(p)) => match inbound(srv, &p) {
                    Ok(true) => {
                        was_identified = true;
                        if let Some(tx) = identified.take() {
                            let _ = tx.send(());
                        }
                    }
                    Ok(false) => {}
                    Err(e) => break Err(e),
                },
                Ok(None) => break Ok(was_identified),
                Err(e) => break Err(e.into()),
            },
            // the writer ends only on a write error (the handle holds the sender): the link is down
            r = &mut out => break Err(match r {
                Ok(Err(e)) => e.into(),
                _ => std::io::Error::other("login link writer ended").into(),
            }),
        }
    };
    out.abort();
    end
}

/// One inbound link packet; `Ok(true)` when it identified this map server.
fn inbound(srv: &Server, p: &[u8]) -> Result<bool, LinkEnd> {
    let op = p.get(..2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]));
    match op {
        intern::INTERN_LOGIN_REQUEST_CONFIG_ANSWER => {
            let Some(a) = intern::parse_config_answer(p) else {
                tracing::warn!("login link: bad 0xFFF2 dropped");
                return Ok(false);
            };
            if !a.auth_ok {
                return Err(LinkEnd::Rejected);
            }
            for race in 0..=3u8 {
                match a.stats.get(&race) {
                    Some(s) => tracing::info!("startup setting race {race}: {s:?}"),
                    None => tracing::warn!("login server sent no startup setting for race {race}"),
                }
            }
            srv.step(StepKind::Link(op), |w| w.startup = a.stats);
            tracing::info!("login link identified");
            Ok(true)
        }
        intern::INTERN_WHISPER_TO_PARTNER => {
            match intern::parse_whisper_to_partner(p) {
                Some(m) => srv.step(StepKind::Link(op), |w| whisper_to_partner(w, m)),
                None => tracing::warn!("login link: bad 0xFFF3 dropped"),
            }
            Ok(false)
        }
        _ => {
            tracing::debug!("login link: unknown packet 0x{op:04X}");
            Ok(false)
        }
    }
}

/// The partner's whisper answers while there is no partner chat service.
const PARTNER_WHISPER_LINES: [&str; 4] = [
    "Sorry, I spaced out for a moment... ask me again?",
    "Hmm? I was daydreaming. Say that once more?",
    "My mind wandered off... try me again!",
    "I didn't quite catch that, could you repeat it?",
];

/// A whisper that matched no online player (0xFFF3). If the target is the named partner of the player `char_id`, the
/// partner whispers back one of [`PARTNER_WHISPER_LINES`]; otherwise the login server is told the whisper failed.
pub fn whisper_to_partner(w: &mut World, m: intern::WhisperToPartner) {
    let partner_name = w
        .online_players()
        .find(|s| w.sessions[s].char_id.is_some_and(|c| c.0 == m.char_id))
        .and_then(|s| w.sessions[&s].pc)
        .and_then(|k| w.pc(k).ok()?.partner)
        .and_then(|p| w.actor(p).ok())
        .map(|p| p.name.clone())
        .filter(|n| !n.is_empty() && n.to_lowercase() == m.target.to_lowercase());
    if let Some(name) = partner_name {
        let n = PARTNER_WHISPER_LINES.len() - 1;
        let line = PARTNER_WHISPER_LINES[usize::try_from(w.rnd(0, n as i32)).unwrap_or(0).min(n)];
        w.link.send_partner_whisper_reply(m.char_id, true, &name, line);
        return;
    }
    w.link.send_partner_whisper_reply(m.char_id, false, &m.target, "");
}
