//! Self-tests of the shared helpers (cargo builds `tests/*/main.rs` as its own test target).

#[path = "mod.rs"]
mod common;

use std::collections::HashMap;

use common::*;
use lumeris_lib::frame::Prefix;
use lumeris_lib::intern::{self, Register};
use lumeris_lib::net::{self, PacketReader, PacketWriter};
use tokio::net::{TcpListener, TcpStream};

/// The map side of the intern link, as the map server's `link::run` speaks it.
async fn map_link() -> (PacketReader<tokio::net::tcp::OwnedReadHalf>, PacketWriter<tokio::net::tcp::OwnedWriteHalf>) {
    let mut s = TcpStream::connect(fake_login().addr).await.unwrap();
    let c = net::connect(&mut s).await.unwrap();
    let (r, w) = s.into_split();
    (PacketReader::new(r, c.clone(), Prefix::U16), PacketWriter::new(w, c, Prefix::U16))
}

fn register(password: &str, port: i32) -> Vec<u8> {
    let r = Register { password: password.into(), host: "127.0.0.1".into(), port, maps: vec![FIXTURE_MAP] };
    intern::build_register(&r).unwrap()
}

#[tokio::test]
async fn fake_login_intern_handshake() {
    let (mut r, mut w) = map_link().await;
    w.send(&register(FAKE_PASSWORD, 40001)).await.unwrap();
    w.send(&intern::build_request_config(intern::VERSION_18)).await.unwrap();
    let a = intern::parse_config_answer(&r.next().await.unwrap().unwrap()).unwrap();
    assert!(a.auth_ok);
    assert_eq!(a.stats.len(), 4);
    assert_eq!(a.stats[&0].start_map, FIXTURE_MAP);
    assert!(fake_login().registrations().iter().any(|g| g.port == 40001 && g.maps == [FIXTURE_MAP]));

    // whisper relayed both ways
    let wh = intern::WhisperToPartner { char_id: 7, target: "bob".into(), message: "hi".into() };
    fake_login().send_to_maps(&intern::build_whisper_to_partner(&wh).unwrap());
    let mut got = r.next().await.unwrap().unwrap();
    while intern::parse_whisper_to_partner(&got).as_ref() != Some(&wh) {
        got = r.next().await.unwrap().unwrap(); // a parallel test's whisper
    }
    w.send(&[0xFF, 0xF4, 0xAB]).await.unwrap();
    for _ in 0..100 {
        if fake_login().received().contains(&vec![0xFF, 0xF4, 0xAB]) {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("FakeLogin did not record the map packet");
}

#[tokio::test]
async fn fake_login_rejects_wrong_password() {
    let (mut r, mut w) = map_link().await;
    w.send(&register("nope", 40002)).await.unwrap();
    let a = intern::parse_config_answer(&r.next().await.unwrap().unwrap()).unwrap();
    assert!(!a.auth_ok && a.stats.is_empty());
    assert!(matches!(r.next().await, Ok(None) | Err(_)));
    assert!(!fake_login().registrations().iter().any(|g| g.port == 40002));
}

/// A server that does the key exchange and echoes every packet back, then sends `00 33` and closes on `FF FF`.
async fn echo_server() -> std::net::SocketAddr {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut s, _) = l.accept().await.unwrap();
        let c = net::accept(&mut s).await.unwrap();
        let (r, w) = s.into_split();
        let mut r = PacketReader::new(r, c.clone(), Prefix::U16);
        let mut w = PacketWriter::new(w, c, Prefix::U16);
        while let Ok(Some(p)) = r.next().await {
            if p == [0xFF, 0xFF] {
                return;
            }
            w.send(&p).await.unwrap();
        }
    });
    addr
}

#[tokio::test]
async fn test_client_key_exchange_and_dsl() {
    let mut c = TestClient::connect(echo_server().await).await.unwrap();
    c.send(&hex("00 32 01")).await;
    c.send(&hex("11 F9 00 00 00 10 04 E2")).await;
    c.send(&hex("11 F9 00 00 00 10 FF FF")).await;
    c.send(&hex("12 2A")).await;
    assert_eq!(c.expect(0x0032).await, hex("00 32 01"));
    c.expect_bytes("11F9 $A 04E2").await;
    assert_eq!(c.ids["A"], [0, 0, 0, 0x10]);
    c.expect_bytes("11F9 $A $Y:2").await;
    c.expect_seq(&[0x122A]).await;
    c.ignore(&[0x0033]);
    c.send(&hex("00 33")).await;
    c.expect_none_for(100).await;
    c.send(&hex("FF FF")).await;
    c.expect_closed().await;
}

#[test]
fn golden_capture_rules() {
    let mut ids = HashMap::new();
    assert_eq!(match_golden(&mut ids, "11 F9 $A", &hex("11F9 00000010")), Ok(()));
    assert!(match_golden(&mut ids, "11 F9 $A", &hex("11F9 00000011")).is_err());
    assert!(match_golden(&mut ids, "11 F9", &hex("11F9 00")).is_err());
    assert!(match_golden(&mut ids, "11 F9 $B:2", &hex("11F9 00")).is_err());
    assert!(match_golden(&mut ids, "11 FA", &hex("11F9")).is_err());
}

#[tokio::test]
async fn pg_fixture_creates_and_drops() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let pg = PgFixture::new("selftest").await;
    let name = pg.name.clone();
    let one: i32 = sqlx::query_scalar("SELECT 1").fetch_one(pg.db.pool()).await.unwrap();
    assert_eq!(one, 1);
    pg.drop_db().await;
    let admin = sqlx::PgPool::connect(&pg_url()).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_database WHERE datname = $1")
        .bind(&name)
        .fetch_one(&admin)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[test]
fn real_data_loads_or_skips() {
    // this binary never installs the fixture, so with the game data present the real data wins
    if bin().is_some() {
        let gd = real_data().expect("real data installed");
        assert!(gd.maps.maps.len() > 1);
    }
}

#[tokio::test]
async fn test_server_key_exchange_and_intern_handshake() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let before = fake_login().registrations().len();
    let Some(s) = TestServer::start().await else { return };
    let _c = s.client().await;
    assert!(fake_login().wait_registered(before + 1).await, "map server did not register at FakeLogin");
    s.stop().await;
}
