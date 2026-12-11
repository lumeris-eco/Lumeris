//! Login server. Supports protocol version 18 only.

pub mod config;
pub mod packets;
pub mod session;
pub mod social;
pub mod world;

use std::sync::{Arc, Mutex};
use std::time::Instant;

use lumeris_db::item::data::ItemDb;
use lumeris_db::pg::Db;
use lumeris_lib::handshake::SigningKey;
use lumeris_lib::limiter::{ConnCounts, Failures, conn_keys};
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

/// Concurrent connections (game clients + map servers). Past this, new connections wait in the
/// listen backlog instead of running the process out of file descriptors.
const MAX_CONNECTIONS: usize = 4096;

pub struct Server {
    pub cfg: config::Config,
    pub db: Db,
    pub items: ItemDb,
    pub world: Mutex<world::World>,
    /// Last wrp-list packet and when it was built: 0x0172 needs no login and sorts the whole char table.
    pub wrp_cache: Mutex<Option<(Instant, Vec<u8>)>>,
    pub(crate) conns_per_ip: Mutex<ConnCounts>,
    /// See `lumeris_lib::limiter`.
    pub(crate) login_failures: Mutex<Failures>,
    /// Answers the client's signed challenge when the key is present.
    pub handshake_key: Option<SigningKey>,
}

/// Accept loop; runs until the task is dropped.
pub async fn run(cfg: config::Config, db: Db, items: ItemDb, listener: TcpListener) {
    if cfg.password == "lumeris" {
        tracing::warn!(
            "map-server password is the default \"lumeris\"; change <Password> in LumerisLogin.xml"
        );
    }
    let handshake_key = SigningKey::from_env();
    if handshake_key.is_none() {
        tracing::warn!(
            "signed client handshake disabled: LUMERIS_HANDSHAKE_N/D are not set or invalid"
        );
    }
    let srv = Arc::new(Server {
        cfg,
        db,
        items,
        world: Mutex::default(),
        wrp_cache: Mutex::default(),
        login_failures: Mutex::default(),
        conns_per_ip: Mutex::default(),
        handshake_key,
    });
    let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    loop {
        let permit = slots.clone().acquire_owned().await.unwrap();
        match listener.accept().await {
            Ok((sock, peer)) => {
                tracing::debug!("new connection from {peer}");
                // Per-IP cap so one host cannot take every slot. Generous because players behind one
                // NAT (internet cafes) share an IP.
                let conn_keys = conn_keys(peer.ip());
                if !srv.conns_per_ip.lock().unwrap().try_add(&conn_keys) {
                    tracing::warn!("{peer}: refused, connection limit for this network reached");
                    continue;
                }
                let _ = sock.set_nodelay(true);
                let srv = srv.clone();
                tokio::spawn(async move {
                    session::run(srv.clone(), sock, peer).await;
                    srv.conns_per_ip.lock().unwrap().remove(&conn_keys);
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
