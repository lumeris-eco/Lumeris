//! `TestServer`: the map server in-process on an ephemeral port with a fresh database and the shared `FakeLogin`,
//! started through the binary's own startup functions (`core::startup`).

use std::net::SocketAddr;
use std::sync::Arc;

use lumeris_map_core::config::{self, Config};
use lumeris_map_core::core::{shutdown, startup};
use lumeris_map_core::db_writer::DbWriter;
use lumeris_map_core::link;
use lumeris_map_core::server::{Server, StepKind};
use lumeris_map_core::testkit::FIXTURE_MAP;
use lumeris_map_core::world::World;
use tokio::net::TcpListener;

use super::{fake_login, real_data, PgFixture, TestClient, FAKE_PASSWORD};

/// The second hosted map (map changes).
pub const SECOND_MAP: u32 = 10023100;

pub struct TestServer {
    pub srv: Arc<Server>,
    pub addr: SocketAddr,
    pub pg: PgFixture,
    writer: Option<DbWriter>,
}

/// The process config pointing the link at the `FakeLogin`; the first `TestServer` of the binary installs it.
fn install_config() {
    let login = fake_login().addr;
    config::install(Config {
        port: 0,
        host: "127.0.0.1".into(),
        login_host: login.ip().to_string(),
        login_port: login.port(),
        login_pass: FAKE_PASSWORD.into(),
        client_encoding: "Shift_JIS".into(),
        hosted_maps: vec![FIXTURE_MAP, SECOND_MAP],
        sql_log: false,
        ..Config::default()
    });
    assert_eq!(
        config::cfg().login_port,
        login.port(),
        "cfg() was read before TestServer installed it"
    );
}

impl TestServer {
    /// `None` ("skipped") without the real game data.
    pub async fn start() -> Option<Self> {
        Self::start_with(|_| {}).await
    }

    /// As `start`, with `setup` run on the world before the server accepts clients (script registry, …).
    pub async fn start_with(setup: impl FnOnce(&mut World)) -> Option<Self> {
        real_data()?;
        install_config();
        let pg = PgFixture::new("srv").await;
        let (queue, writer) = DbWriter::start(pg.db.clone());
        let mut world = startup::new_world(queue).expect("world");
        setup(&mut world);
        let srv = Server::new(world, Some(pg.db.clone()));
        let (id_tx, id_rx) = tokio::sync::oneshot::channel();
        tokio::spawn(link::run(
            srv.clone(),
            link::LinkConfig::from_cfg(),
            Some(id_tx),
        ));
        id_rx.await.expect("identified at FakeLogin");
        startup::after_link(&srv, &pg.db).await.expect("after link");
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        startup::start_tasks(&srv);
        tokio::spawn(startup::accept(srv.clone(), listener));
        Some(Self {
            srv,
            addr,
            pg,
            writer: Some(writer),
        })
    }

    /// A new client that completed the key exchange.
    pub async fn client(&self) -> TestClient {
        TestClient::connect(self.addr)
            .await
            .expect("key exchange with the map server")
    }

    /// One step on the server's world.
    pub fn step<R>(&self, f: impl FnOnce(&mut World) -> R) -> R {
        self.srv.step(StepKind::Console, f)
    }

    /// Waits until every DB job queued so far has run.
    pub async fn barrier(&self) {
        let q = self.step(|w| w.db.clone());
        q.barrier().await;
    }

    /// The server's shutdown path: logouts, saves, DB writer drained.
    pub async fn shutdown(&mut self) {
        shutdown::shutdown(self.srv.clone(), self.writer.take()).await;
    }

    pub async fn stop(self) {
        self.pg.drop_db().await;
    }
}
