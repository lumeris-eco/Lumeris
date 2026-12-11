//! The validation server: the first server the game client talks to (version handshake, login check, server list),
//! before it moves on to the login server.

pub mod config;
pub mod packets;
pub mod session;

use std::sync::{Arc, Mutex};
use std::time::Instant;

use lumeris_db::pg::Db;
use lumeris_lib::handshake::SigningKey;
use lumeris_lib::limiter::{ConnCounts, Failures, conn_keys};
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

/// Concurrent connections; past this, new ones wait in the listen backlog.
const MAX_CONNECTIONS: usize = 4096;

pub struct Server {
    pub cfg: config::Config,
    pub db: Db,
    pub(crate) conns_per_ip: Mutex<ConnCounts>,
    /// Brute-force limiter state shared by all sessions (see the `limiter` module).
    pub(crate) login_failures: Mutex<Failures>,
    /// Last map-server probe and its time. Async so concurrent logins wait for one probe instead of each opening a
    /// socket.
    pub(crate) map_probe: tokio::sync::Mutex<Option<(Instant, bool)>>,
    /// Answers the client's signed challenge when the key is present.
    pub handshake_key: Option<SigningKey>,
}

/// Accept loop; runs until the task is dropped.
pub async fn run(cfg: config::Config, db: Db, listener: TcpListener) {
    let handshake_key = SigningKey::from_env();
    if handshake_key.is_none() {
        tracing::warn!(
            "signed client handshake disabled: LUMERIS_HANDSHAKE_N/D are not set or invalid"
        );
    }
    let srv = Arc::new(Server {
        cfg,
        db,
        conns_per_ip: Mutex::default(),
        login_failures: Mutex::default(),
        map_probe: Default::default(),
        handshake_key,
    });
    let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    loop {
        let permit = slots.clone().acquire_owned().await.unwrap();
        match listener.accept().await {
            Ok((sock, peer)) => {
                let keys = conn_keys(peer.ip());
                if !srv.conns_per_ip.lock().unwrap().try_add(&keys) {
                    tracing::warn!("{peer}: refused, connection limit for this network reached");
                    continue;
                }
                let _ = sock.set_nodelay(true);
                let srv = srv.clone();
                tokio::spawn(async move {
                    session::run(srv.clone(), sock, peer).await;
                    srv.conns_per_ip.lock().unwrap().remove(&keys);
                    drop(permit);
                });
            }
            // e.g. EMFILE: keep serving the existing sessions
            Err(e) => {
                tracing::error!("accept: {e}");
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        }
    }
}
