//! End-to-end: real TCP + dev PostgreSQL (LUMERIS_TEST_PG),
//! with the shipped server config and item data.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use lumeris_db::item::data::ItemDb;
use lumeris_db::pg::{Db, md5_hex, password_challenge};
use lumeris_lib::frame::Prefix;
use lumeris_lib::net::{self, PacketReader, PacketWriter};
use lumeris_login::packets::intern;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

const MAP_PORT: i32 = 12002;
const START_MAP: u32 = 30204000;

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

    async fn version(&mut self) {
        self.send(&[0, 1, 0, 0, 1, 2, 3, 4, 5, 6]).await;
        assert_eq!(self.expect(0xFFFF).await.len(), 22);
        assert_eq!(
            self.expect(0x0002).await[4..10],
            [1, 2, 3, 4, 5, 6],
            "version-ack echoes the client version"
        );
        let a = self.expect(0x001E).await;
        self.front = u32::from_be_bytes(a[2..6].try_into().unwrap());
        self.back = u32::from_be_bytes(a[6..10].try_into().unwrap());
        self.expect(0x0150).await;
    }

    /// Sends LOGIN and returns the login-ack result.
    async fn login(&mut self, user: &str, pass: &str) -> i32 {
        let hash = password_challenge(&md5_hex(pass), self.front, self.back);
        let mut p = vec![0x00, 0x1F, user.len() as u8 + 1];
        p.extend_from_slice(user.as_bytes());
        p.extend_from_slice(&[0, hash.len() as u8 + 1]);
        p.extend_from_slice(hash.as_bytes());
        p.extend_from_slice(&[0, 0, 0xAB, 0xCD, 0x12, 0x34, 0x56, 0x78]); // NUL, pad byte, MAC
        self.send(&p).await;
        i32::from_be_bytes(self.expect(0x0020).await[2..6].try_into().unwrap())
    }

    /// char-data + char-equip.
    async fn char_list(&mut self) -> (Vec<u8>, Vec<u8>) {
        (self.expect(0x0028).await, self.expect(0x0029).await)
    }

    async fn create(&mut self, slot: u8, name: &str, race: u8, gender: u8, hair: u8, color: u8) {
        let mut p = vec![0x00, 0xA0, slot, name.len() as u8];
        p.extend_from_slice(name.as_bytes());
        p.extend_from_slice(&[race, gender, 0, hair, color, 0, 1]);
        self.send(&p).await;
    }

    async fn create_ack(&mut self) -> i32 {
        let r = i32::from_be_bytes(self.expect(0x00A1).await[2..6].try_into().unwrap());
        self.char_list().await;
        r
    }

    /// Login, create one char in slot 0, select it, char-status with no friends/gifts. Returns its char id.
    async fn enter(&mut self, db: &Db, user: &str, name: &str) -> u32 {
        self.version().await;
        assert_eq!(self.login(user, "pw").await, 0);
        self.char_list().await;
        self.create(0, name, 0, 0, 1, 50).await;
        assert_eq!(self.create_ack().await, 0);
        self.send(&[0x00, 0xA7, 0]).await;
        self.expect(0x00A8).await;
        self.send(&[0x00, 0x2A, 0]).await;
        self.expect(0x002B).await;
        self.expect(0x00DD).await;
        self.expect(0x00DE).await;
        let account = db.get_account(user).await.unwrap().unwrap().account_id;
        db.get_chars(account).await.unwrap()[0].0.char_id
    }

    async fn whisper(&mut self, to: &str, text: &str) {
        let mut p = vec![0x00, 0xC9, to.len() as u8 + 1];
        p.extend_from_slice(to.as_bytes());
        p.extend_from_slice(&[0, text.len() as u8 + 1]);
        p.extend_from_slice(text.as_bytes());
        p.push(0);
        self.send(&p).await;
    }
}

/// The data directory (`run/` with a `DB` folder) in the crate's nearest ancestor that has one; None = skip.
fn data_dir() -> Option<PathBuf> {
    let bin = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("run"))
        .find(|b| b.join("DB").is_dir());
    if bin.is_none() {
        eprintln!("run/ missing: skipped");
    }
    bin
}

fn equip(e: &[u8], slot: usize, j: usize) -> u32 {
    let at = 3 + slot * 57 + j * 4;
    u32::from_be_bytes(e[at..at + 4].try_into().unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn login_server_end_to_end() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(data_dir) = data_dir() else { return };
    let base = std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG");
    let name = format!("lumeris_test_login_e2e_{}", std::process::id()); // runs sharing a server must not drop each other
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
    db.create_account("alice", "secret").await.unwrap();
    db.create_account("bob", "hunter2").await.unwrap();
    db.create_account("carol", "pw").await.unwrap();
    db.create_account("dave", "pw").await.unwrap();

    let xml = std::fs::read_to_string(data_dir.join("Config/LumerisLogin.xml"))
        .unwrap()
        ;
    let cfg = lumeris_login::config::parse(&xml).unwrap();
    let items = ItemDb::load(&data_dir.join("DB"), cfg.db_encoding).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(lumeris_login::run(cfg, db.clone(), items, listener));

    // No map server yet: IPBLOCK.
    let mut c1 = Conn::open(addr).await;
    c1.version().await;
    assert_eq!(c1.login("alice", "secret").await, -6);

    // A map server with the wrong password gets auth_ok=0 and is dropped.
    let reg = |password: &str| intern::Register {
        password: password.into(),
        host: "127.0.0.1".into(),
        port: MAP_PORT,
        maps: vec![START_MAP],
    };
    let mut bad = Conn::open(addr).await;
    bad.send(&intern::build_register(&reg("nope")).unwrap())
        .await;
    let a = intern::parse_config_answer(&bad.expect(0xFFF2).await).unwrap();
    assert!(!a.auth_ok && a.stats.is_empty());
    bad.expect_closed().await;

    let mut map = Conn::open(addr).await;
    map.send(&intern::build_register(&reg("lumeris")).unwrap())
        .await;
    map.send(&intern::build_request_config(intern::VERSION_18))
        .await;
    let a = intern::parse_config_answer(&map.expect(0xFFF2).await).unwrap();
    assert!(a.auth_ok);
    assert_eq!(a.stats.len(), 4);
    assert_eq!(a.stats[&0].start_map, START_MAP);

    // Wrong password, then a good login with an empty char list.
    assert_eq!(c1.login("alice", "wrong").await, -3);
    assert_eq!(c1.login("alice", "secret").await, 0);
    let (data, _) = c1.char_list().await;
    assert_eq!(data.len(), 156);

    // Emil male, hair 1 colour 50.
    c1.create(0, "Hero", 0, 0, 1, 50).await;
    assert_eq!(c1.expect(0x00A1).await[2..6], [0, 0, 0, 0]);
    let (data, eq) = c1.char_list().await;
    assert_eq!(&data[3..8], b"\x04Hero");
    assert_eq!(equip(&eq, 0, 5), 50000000); // UPPER_BODY
    assert_eq!(equip(&eq, 0, 6), 50010300); // LOWER_BODY
    assert_eq!(equip(&eq, 0, 10), 50060150); // SHOES
    c1.create(1, "hero", 0, 0, 1, 50).await;
    assert_eq!(c1.create_ack().await, -98);
    c1.create(0, "Other", 0, 0, 1, 50).await;
    assert_eq!(c1.create_ack().await, -99);
    c1.create(1, "a\tb", 0, 0, 1, 50).await;
    assert_eq!(c1.create_ack().await, -96);
    // unknown race: the name check still answers first
    c1.create(1, "hero", 9, 0, 1, 50).await;
    assert_eq!(c1.create_ack().await, -98);
    // slot >= 4 and unknown race with a free name: no reply (the PONG comes first)
    c1.create(4, "Slot4", 0, 0, 1, 50).await;
    c1.create(1, "Alien", 9, 0, 1, 50).await;
    c1.send(&[0x00, 0x0A]).await;
    c1.expect(0x000B).await;

    c1.send(&[0x00, 0xA7, 0]).await;
    assert_eq!(c1.expect(0x00A8).await[2..6], START_MAP.to_be_bytes());
    c1.send(&[0x00, 0x32, 0, 0, 0, 0]).await;
    let p = c1.expect(0x0033).await;
    assert_eq!(p[2], 1);
    assert_eq!(&p[3..14], b"\x0a127.0.0.1\0");
    assert_eq!(p[14..18], MAP_PORT.to_be_bytes());
    c1.send(&[0x00, 0x2A, 0]).await;
    c1.expect(0x002B).await;
    c1.expect(0x00DD).await;
    c1.expect(0x00DE).await;

    c1.send(&[0x00, 0xA5, 0, 5, b'1', b'1', b'1', b'1', 0])
        .await;
    assert_eq!(c1.expect(0x00A6).await[2], 0x9C);
    assert!(c1.char_list().await.0.windows(4).any(|w| w == b"Hero"));
    // the client sends the PIN as md5 hex: md5("0000")
    let mut del = vec![0x00, 0xA5, 0, 33];
    del.extend_from_slice(b"4a7d1ed414474e4033ac29ccb8653d9b\0");
    c1.send(&del).await;
    assert_eq!(c1.expect(0x00A6).await[2], 0);
    assert_eq!(c1.char_list().await.0.len(), 156);

    // Duplicate login (case-insensitive) kicks the first session and is refused; a retry works.
    let mut c2 = Conn::open(addr).await;
    c2.version().await;
    assert_eq!(c2.login("ALICE", "secret").await, -5);
    c1.expect_closed().await;
    assert_eq!(c2.login("alice", "secret").await, 0);
    c2.char_list().await;

    // Bad hair colour: no ack, disconnect, banned.
    let mut c3 = Conn::open(addr).await;
    c3.version().await;
    assert_eq!(c3.login("bob", "hunter2").await, 0);
    c3.char_list().await;
    c3.create(0, "Cheater", 0, 0, 1, 99).await;
    c3.expect_closed().await;
    assert!(db.get_account("bob").await.unwrap().unwrap().banned);
    let mut c4 = Conn::open(addr).await;
    c4.version().await;
    assert_eq!(c4.login("bob", "hunter2").await, -4);

    // Social: friend invite/accept/list/offline status, whispers, WRP list.
    let mut ca = Conn::open(addr).await;
    let carol = ca.enter(&db, "carol", "Carol").await;
    let mut da = Conn::open(addr).await;
    let dave = da.enter(&db, "dave", "Dave").await;
    let reply = |r: u32| [&[0x00, 0xD4][..], &r.to_be_bytes(), &[0; 4]].concat();
    ca.send(&[&[0x00, 0xD2][..], &dave.to_be_bytes()].concat())
        .await;
    let inv = da.expect(0x00D3).await;
    assert_eq!(inv[2..6], carol.to_be_bytes());
    assert_eq!(&inv[6..13], b"\x06Carol\0");
    // the inviter cannot accept its own invite
    ca.send(&reply(1)).await;
    assert_eq!(ca.expect(0x00D6).await[2..6], (-5i32).to_be_bytes());
    da.send(&reply(1)).await;
    assert_eq!(da.expect(0x00D5).await[2..6], carol.to_be_bytes());
    assert_eq!(da.expect(0x00DC).await[2..6], carol.to_be_bytes());
    assert_eq!(ca.expect(0x00D5).await[2..6], dave.to_be_bytes());
    assert_eq!(ca.expect(0x00DC).await[2..6], dave.to_be_bytes());
    // the invite is consumed
    da.send(&reply(1)).await;
    assert_eq!(da.expect(0x00D6).await[2..6], (-5i32).to_be_bytes());
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM friend")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(rows, 2);

    // Friend list on char-status: Dave online (status 1 at [18+N], N = 5); Dave hears Carol's status.
    ca.send(&[0x00, 0x2A, 0]).await;
    ca.expect(0x002B).await;
    ca.expect(0x00DD).await;
    let info = ca.expect(0x00DC).await;
    assert_eq!(&info[6..12], b"\x05Dave\0");
    assert_eq!(info[23], 1);
    ca.expect(0x00DE).await;
    assert_eq!(
        da.expect(0x00ED).await[2..7],
        [&carol.to_be_bytes()[..], &[1]].concat()[..]
    );
    da.expect(0x00E3).await;

    // Whisper to an online char, then to an unknown name via the map server (partner fallback).
    ca.whisper("Dave", "hi").await;
    assert_eq!(&da.expect(0x00CE).await[2..], b"\x06Carol\0\x03hi\0");
    ca.whisper("Nobody", "yo").await;
    let w = intern::parse_whisper_to_partner(&map.expect(0xFFF3).await).unwrap();
    assert_eq!(
        (w.char_id, w.target.as_str(), w.message.as_str()),
        (carol, "Nobody", "yo")
    );
    let back = |ok| intern::PartnerWhisperReply {
        char_id: carol,
        ok,
        sender: "Nobody".into(),
        content: "beep".into(),
    };
    map.send(&intern::build_partner_whisper_reply(&back(true)).unwrap())
        .await;
    assert_eq!(&ca.expect(0x00CE).await[2..], b"\x07Nobody\0\x05beep\0");
    map.send(&intern::build_partner_whisper_reply(&back(false)).unwrap())
        .await;
    let f = ca.expect(0x00CA).await;
    assert_eq!(f[2..6], [0xFF; 4]);
    assert_eq!(&f[6..], b"\x07Nobody\0");

    // WRP ranking: two chars exist.
    ca.send(&[0x01, 0x72]).await;
    assert_eq!(ca.expect(0x0173).await[2], 2);

    // Dave disconnects: Carol gets status OFFLINE.
    drop(da);
    assert_eq!(
        ca.expect(0x00ED).await[2..7],
        [&dave.to_be_bytes()[..], &[0]].concat()[..]
    );
    ca.expect(0x00E3).await;

    // INTERN opcodes on a game connection: dropped and disconnected, nothing sent.
    let mut g = Conn::open(addr).await;
    g.version().await;
    g.send(&intern::build_partner_whisper_reply(&back(true)).unwrap())
        .await;
    g.expect_closed().await;
    let mut g = Conn::open(addr).await;
    g.version().await;
    g.send(&intern::build_request_config(intern::VERSION_18))
        .await;
    g.expect_closed().await;

    // A second map server on another map; dropping it keeps the first one's maps.
    let mut map2 = Conn::open(addr).await;
    map2.send(
        &intern::build_register(&intern::Register {
            port: MAP_PORT + 1,
            maps: vec![10000000],
            ..reg("lumeris")
        })
        .unwrap(),
    )
    .await;
    map2.send(&intern::build_request_config(intern::VERSION_18))
        .await;
    assert!(
        intern::parse_config_answer(&map2.expect(0xFFF2).await)
            .unwrap()
            .auth_ok
    );
    drop(map2);
    tokio::time::sleep(Duration::from_millis(200)).await;
    ca.send(&[0x00, 0x32, 0, 0, 0, 0]).await;
    assert_eq!(ca.expect(0x0033).await[2], 1);

    // The last map server goes away: redirects fail and logins get IPBLOCK.
    drop(map);
    tokio::time::sleep(Duration::from_millis(200)).await;
    ca.send(&[0x00, 0x32, 0, 0, 0, 0]).await;
    assert_eq!(ca.expect(0x0033).await[2], 255);
    let mut c5 = Conn::open(addr).await;
    c5.version().await;
    assert_eq!(c5.login("dave", "pw").await, -6);

    server.abort();
    lumeris_db::pg::drop_database(admin.pool(), &name).await.unwrap();
}
