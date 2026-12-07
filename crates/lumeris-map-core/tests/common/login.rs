//! `FakeLogin`: answers the map -> login intern link the way the login server does (handshake and registration)
//! and records what the map sends. One per test binary on its own thread, because `cfg()` (login address) is
//! process-wide and each `#[tokio::test]` has its own runtime.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use lumeris_lib::frame::Prefix;
use lumeris_lib::intern::{self, Register};
use lumeris_lib::net::{self, PacketReader, PacketWriter};
use lumeris_lib::startup::StartupSetting;
use lumeris_map_core::testkit::{op, FIXTURE_MAP};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

pub const FAKE_PASSWORD: &str = "lumeris";

#[derive(Default)]
struct Log {
    registered: Vec<Register>,
    /// Every packet after the handshake (whispers, partner replies, ...).
    received: Vec<Vec<u8>>,
    links: Vec<mpsc::UnboundedSender<Vec<u8>>>,
}

pub struct FakeLogin {
    pub addr: SocketAddr,
    log: Arc<Mutex<Log>>,
}

/// The binary's `FakeLogin`, started on first use.
pub fn fake_login() -> &'static FakeLogin {
    static FAKE: OnceLock<FakeLogin> = OnceLock::new();
    FAKE.get_or_init(|| {
        let std_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind FakeLogin");
        std_listener.set_nonblocking(true).unwrap();
        let addr = std_listener.local_addr().unwrap();
        let log = Arc::new(Mutex::new(Log::default()));
        let l = log.clone();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async move {
                let listener = TcpListener::from_std(std_listener).unwrap();
                while let Ok((sock, _)) = listener.accept().await {
                    tokio::spawn(serve(sock, l.clone()));
                }
            });
        });
        FakeLogin { addr, log }
    })
}

/// `<StartStatus>` per race 0..=3, starting on `FIXTURE_MAP` (128, 128).
pub fn start_status() -> BTreeMap<u8, StartupSetting> {
    let s = StartupSetting {
        str_: 8,
        dex: 8,
        int: 8,
        vit: 8,
        agi: 8,
        mag: 8,
        start_map: FIXTURE_MAP,
        x: 128,
        y: 128,
    };
    (0..=3).map(|race| (race, s)).collect()
}

async fn serve(mut sock: TcpStream, log: Arc<Mutex<Log>>) {
    let Ok(c) = net::accept(&mut sock).await else {
        return;
    };
    let (r, w) = sock.into_split();
    let mut r = PacketReader::new(r, c.clone(), Prefix::U16);
    let mut w = PacketWriter::new(w, c, Prefix::U16);
    let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();
    tokio::spawn(async move {
        while let Some(p) = rx.recv().await {
            if w.send(&p).await.is_err() {
                break;
            }
        }
    });
    let lock = || log.lock().unwrap_or_else(PoisonError::into_inner);
    let mut auth = false;
    while let Ok(Some(p)) = r.next().await {
        match op(&p) {
            intern::INTERN_LOGIN_REGISTER => {
                let Some(reg) = intern::parse_register(&p) else {
                    return;
                };
                if reg.password != FAKE_PASSWORD {
                    let _ = tx.send(intern::build_config_answer(false, &BTreeMap::new()));
                    return;
                }
                auth = true;
                let mut l = lock();
                l.registered.push(reg);
                l.links.push(tx.clone());
            }
            intern::INTERN_LOGIN_REQUEST_CONFIG => {
                if intern::parse_request_config(&p).is_none() {
                    return;
                }
                let _ = tx.send(intern::build_config_answer(
                    auth,
                    &if auth {
                        start_status()
                    } else {
                        BTreeMap::new()
                    },
                ));
                if !auth {
                    return;
                }
            }
            _ => lock().received.push(p),
        }
    }
}

impl FakeLogin {
    fn lock(&self) -> std::sync::MutexGuard<'_, Log> {
        self.log.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Every accepted 0xFFF0, in arrival order.
    pub fn registrations(&self) -> Vec<Register> {
        self.lock().registered.clone()
    }

    /// Packets the map servers sent after their handshake.
    pub fn received(&self) -> Vec<Vec<u8>> {
        self.lock().received.clone()
    }

    /// Sends `pkt` (e.g. 0xFFF3 whisper) to every registered map server.
    pub fn send_to_maps(&self, pkt: &[u8]) {
        for l in &self.lock().links {
            let _ = l.send(pkt.to_vec());
        }
    }

    /// Waits up to 5 s until at least `n` registrations arrived.
    pub async fn wait_registered(&self, n: usize) -> bool {
        for _ in 0..500 {
            if self.lock().registered.len() >= n {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        false
    }
}
