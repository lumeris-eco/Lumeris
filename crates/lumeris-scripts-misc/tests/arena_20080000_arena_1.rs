//! Arena master mode switch and the daily stamp book exchange on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::PlayerMode;
use lumeris_db::ids::ActorKey;
use lumeris_scripts_misc::arena_20080000_arena_1::EVENTS;
use support::*;

const MASTER: u32 = 11000405;
const BOOK: u32 = 19230000;
const CANS: [u32; 2] = [10066307, 10066308];

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn mode(s: &TestServer, k: ActorKey) -> PlayerMode {
    s.step(|w| w.pc(k).unwrap().mode())
}

fn stamps(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().a_int["DailyStamp"])
}

fn set_stamps(s: &TestServer, k: ActorKey, n: i32) {
    s.step(|w| w.pc_mut(k).unwrap().a_int["DailyStamp"] = n);
}

fn cans(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| CANS.iter().map(|&id| count(w, k, id)).sum())
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (MASTER, "Script.M20080000.S11000405"),
        (11000628, "Script.M20080011.S11000628"),
        (18000247, "Script.M50072000.S18000247"),
        (11002232, "Script.M50072000.S11002232"),
        (19230003, "Script.M19230003.S19230003"),
        (19230002, "Script.M19230002.S19230002"),
        (BOOK, "Script.M19230000.S19230000"),
        (19230001, "Script.M19230001.S19230001"),
        (11001783, "Script.M11001783.S11001783"),
        (11001579, "Script.M12035100.S11001579"),
        (11001580, "Script.M12035200.S11001580"),
        (12001184, "Script.M12020001.S12001184"),
        (12001183, "Script.M12020001.S12001183"),
        (11001628, "Script.M12021000.S11001628"),
        (11001610, "Script.M12021000.S11001610"),
        (11001600, "Script.M12021000.S11001600"),
        (12002093, "Script.M12021000.S12002093"),
        (12002097, "Script.M12021000.S12002097"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// Joining the arena sets coliseum mode; the next talk offers to give up and sets normal mode again.
#[tokio::test]
async fn master_switches_arena_mode() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "arena").await;
    let k = a.key(&s);
    a.activate(&s, MASTER).await;
    let got = a.select(1).await;
    has(&got, 0x05DD);
    assert_eq!(mode(&s, k), PlayerMode::ColiseumMode);

    a.activate(&s, MASTER).await;
    a.select(1).await;
    assert_eq!(mode(&s, k), PlayerMode::ColiseumMode, "\"Don't give up\" keeps the mode");

    a.activate(&s, MASTER).await;
    let got = a.select(2).await;
    has(&got, 0x05DD);
    assert_eq!(mode(&s, k), PlayerMode::Normal);
}

/// Five stamps buy one recovery can pack and reset the counter; four stamps show no menu.
#[tokio::test]
async fn stamp_book_trades_five_stamps() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "stamper").await;
    let k = a.key(&s);

    set_stamps(&s, k, 4);
    let got = a.activate(&s, BOOK).await;
    has(&got, 0x05DD);
    assert_eq!(cans(&s, k), 0);
    assert_eq!(stamps(&s, k), 4);

    set_stamps(&s, k, 5);
    a.activate(&s, BOOK).await;
    a.select(2).await;
    assert_eq!(cans(&s, k), 1);
    assert_eq!(stamps(&s, k), 0);
}

/// Abuse: the stamps are spent while the prize menu is open, so the exchange gives nothing.
#[tokio::test]
async fn stamp_book_rechecks_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "cheater").await;
    let k = a.key(&s);
    set_stamps(&s, k, 5);
    a.activate(&s, BOOK).await;
    set_stamps(&s, k, 0);
    let got = a.select(2).await;
    has(&got, 0x05DD);
    assert_eq!(cans(&s, k), 0);

    set_stamps(&s, k, 10);
    a.activate(&s, BOOK).await;
    set_stamps(&s, k, 9);
    a.select(2).await;
    assert!(s.step(|w| held(w, k)).is_empty(), "no 10-stamp prize with 9 stamps");
}
