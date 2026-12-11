//! End-to-end: real TCP + dev PostgreSQL (LUMERIS_TEST_PG), with the config file of the shipped data directory.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use lumeris_db::pg::{Db, md5_hex, password_challenge};
use lumeris_lib::frame::Prefix;
use lumeris_lib::net::{self, PacketReader, PacketWriter};
use lumeris_validation::config::Config;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

const VERSION: [u8; 6] = [1, 2, 3, 4, 5, 6];

struct Conn {
    r: PacketReader<OwnedReadHalf>,
    w: PacketWriter<OwnedWriteHalf>,
    front: u32,
    back: u32,
}

impl Conn {
    async fn open(addr: SocketAddr) -> Conn {
        let mut s = TcpStream::connect(addr).await.unwrap();
        let c = net::connect(&mut s).await.unwrap();
        let (r, w) = s.into_split();
        Conn {
            r: PacketReader::new(r, c.clone(), Prefix::U16),
            w: PacketWriter::new(w, c, Prefix::U16),
            front: 0,
            back: 0,
        }
    }

    async fn send(&mut self, p: &[u8]) {
        self.w.send(p).await.unwrap();
    }

    async fn expect(&mut self, op: u16) -> Vec<u8> {
        let p = timeout(Duration::from_secs(5), self.r.next())
            .await
            .expect("timeout")
            .unwrap()
            .expect("eof");
        assert_eq!(u16::from_be_bytes([p[0], p[1]]), op, "packet {p:02x?}");
        p
    }

    async fn expect_closed(&mut self) {
        use std::io::ErrorKind::{ConnectionReset, UnexpectedEof};
        match timeout(Duration::from_secs(5), self.r.next())
            .await
            .expect("timeout")
        {
            Ok(None) => {}
            Err(e) if matches!(e.kind(), ConnectionReset | UnexpectedEof) => {}
            Err(e) => panic!("expected close, got error {e}"),
            Ok(Some(p)) => panic!("expected close, got {p:02x?}"),
        }
    }

    async fn ping(&mut self) {
        self.send(&[0x00, 0x0A, 0, 0, 0, 0]).await;
        assert_eq!(self.expect(0x000B).await, [0x00, 0x0B, 0, 0, 0, 0]);
    }

    /// Raw blob, version-ack, login-allowed and nothing else (no request-nya, unlike the login server).
    async fn version(&mut self, v: [u8; 6]) {
        self.send(&[&[0x00, 0x01, 0, 0][..], &v].concat()).await;
        assert_eq!(self.expect(0xFFFF).await.len(), 22);
        assert_eq!(
            self.expect(0x0002).await,
            [&[0x00, 0x02, 0, 0][..], &v].concat(),
            "version-ack echoes the client version"
        );
        let a = self.expect(0x001E).await;
        assert_eq!(a.len(), 10);
        self.front = u32::from_be_bytes(a[2..6].try_into().unwrap());
        self.back = u32::from_be_bytes(a[6..10].try_into().unwrap());
        assert!(self.front < 1 << 31 && self.back < 1 << 31);
        self.ping().await;
    }

    /// LOGIN (username/password only, the fields this server reads). Always login-ack OK first; returns the second
    /// login-ack's result (after which the server must close), or `None` if the login passed.
    async fn login(&mut self, user: &str, pass: &str) -> Option<i32> {
        let hash = password_challenge(&md5_hex(pass), self.front, self.back);
        let mut p = vec![0x00, 0x1F, user.len() as u8 + 1];
        p.extend_from_slice(user.as_bytes());
        p.extend_from_slice(&[0, hash.len() as u8 + 1]);
        p.extend_from_slice(hash.as_bytes());
        p.push(0);
        self.send(&p).await;
        let ok = self.expect(0x0020).await;
        assert_eq!(ok, [&[0x00, 0x20][..], &[0; 17]].concat());
        // a PING after a passed login gets its PONG; after a refusal the connection closes first
        self.send(&[0x00, 0x0A, 0, 0, 0, 0]).await;
        let p = timeout(Duration::from_secs(5), self.r.next())
            .await
            .expect("timeout")
            .unwrap()
            .expect("eof");
        match u16::from_be_bytes([p[0], p[1]]) {
            0x000B => None,
            0x0020 => {
                assert_eq!(p.len(), 19);
                self.expect_closed().await;
                Some(i32::from_be_bytes(p[2..6].try_into().unwrap()))
            }
            op => panic!("unexpected {op:#06x}"),
        }
    }
}

/// The shipped data directory in the crate's nearest ancestor that has one; `None` = skip.
fn data_dir() -> Option<PathBuf> {
    let bin = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("run"))
        .find(|b| b.join("Config/LumerisValidation.xml").is_file());
    if bin.is_none() {
        eprintln!("run/ missing: skipped");
    }
    bin
}

async fn start(cfg: Config, db: &Db) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(lumeris_validation::run(cfg, db.clone(), listener));
    addr
}

async fn session(addr: SocketAddr, user: &str, pass: &str, v: [u8; 6]) -> Option<i32> {
    let mut c = Conn::open(addr).await;
    c.version(v).await;
    c.login(user, pass).await
}

#[tokio::test(flavor = "multi_thread")]
async fn validation_server_end_to_end() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(data_dir) = data_dir() else { return };
    let base = std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG");
    let name = format!("lumeris_test_validation_e2e_{}", std::process::id());
    let admin = Db::connect(&base).await.unwrap();
    for sql in [
        format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
        format!("CREATE DATABASE \"{name}\""),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(admin.pool())
            .await
            .unwrap();
    }
    let db = Db::connect(&format!("{base}/{name}")).await.unwrap();
    db.migrate().await.unwrap();
    for (user, gm, banned) in [
        ("alice", 0, 0),
        ("bob", 0, 1),
        ("gm", 50, 0),
        ("admin", 250, 0),
    ] {
        db.create_account(user, "pw").await.unwrap();
        sqlx::query("UPDATE login SET gmlevel=$1, banned=$2 WHERE username=$3")
            .bind(gm as i16)
            .bind(banned as i16)
            .bind(user)
            .execute(db.pool())
            .await
            .unwrap();
    }

    let xml = std::fs::read_to_string(data_dir.join("Config/LumerisValidation.xml"))
        .unwrap()
        ;
    let shipped = lumeris_validation::config::parse(&xml).unwrap();
    // A port nothing listens on, and one with a live listener (the probe only needs the TCP connect).
    let dead_port = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let map = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let cfg = |map_port: u16| Config {
        map_server_host: "127.0.0.1".into(),
        map_server_port: map_port,
        ..shipped.clone()
    };

    // Map server down: players get "maintenance", GMs (>= 50) pass.
    let down = start(cfg(dead_port), &db).await;
    assert_eq!(session(down, "alice", "pw", VERSION).await, Some(-6));
    assert_eq!(session(down, "gm", "pw", VERSION).await, None);

    let up = start(cfg(map.local_addr().unwrap().port()), &db).await;
    assert_eq!(session(up, "alice", "wrong", VERSION).await, Some(-3));
    assert_eq!(session(up, "nobody", "pw", VERSION).await, Some(-3)); // unknown user
    assert_eq!(session(up, "bob", "pw", VERSION).await, Some(-4));

    // Passed login, then unknown-list and the server list (once per connection).
    let mut c = Conn::open(up).await;
    c.version(VERSION).await;
    assert_eq!(c.login("ALICE", "pw").await, None); // case-insensitive name, as in the login server
    c.send(&[0x00, 0x2F, 0, 0, 0, 0]).await;
    assert_eq!(c.expect(0x0030).await, [0x00, 0x30, 0, 0, 0, 0]);
    c.send(&[0x00, 0x31]).await;
    assert_eq!(c.expect(0x0032).await, [0x00, 0x32]);
    let ip = "127.0.0.1:12001";
    let ips = format!("T{ip},{ip},{ip},{ip}\0");
    let name = format!("{}\0", shipped.server_name);
    let want = [
        &[0x00, 0x33, name.len() as u8][..],
        name.as_bytes(),
        &[ips.len() as u8],
        ips.as_bytes(),
    ]
    .concat();
    assert_eq!(c.expect(0x0033).await, want);
    assert_eq!(c.expect(0x0034).await, [0x00, 0x34]);
    c.ping().await;
    c.send(&[0x00, 0x31]).await;
    c.expect_closed().await;

    // Server closed: only GM > 200 passes; an unknown name is refused like a non-GM.
    let closed = start(
        Config {
            server_close: true,
            map_server_check: false,
            ..cfg(dead_port)
        },
        &db,
    )
    .await;
    assert_eq!(session(closed, "nobody", "pw", VERSION).await, Some(-6));
    assert_eq!(session(closed, "gm", "pw", VERSION).await, Some(-6));
    assert_eq!(session(closed, "admin", "pw", VERSION).await, None);

    // Version lock: a non-whitelisted client gets error 101 unless the account is a GM (>= 50).
    let locked = Config {
        client_version_lock: true,
        client_version_whitelist: vec!["0102030405FF".into()],
        map_server_check: false,
        ..cfg(dead_port)
    };
    let locked = start(locked, &db).await;
    assert_eq!(session(locked, "alice", "pw", VERSION).await, Some(-11));
    assert_eq!(session(locked, "gm", "pw", VERSION).await, None);
    assert_eq!(
        session(locked, "alice", "pw", [1, 2, 3, 4, 5, 0xFF]).await,
        None
    );

    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP DATABASE \"{name}\" WITH (FORCE)"
    )))
    .execute(admin.pool())
    .await
    .unwrap();
}
