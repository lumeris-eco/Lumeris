//! Trash Cans on the real server: the registry, the first use, the discard window, the Nekomata Momo quest steps
//! and the one-time whiskers.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Neko_01, Neko_06, World_01};
use lumeris_scripts_misc::npc_trash_can::{EVENTS, WHISKERS};
use support::*;

const BIN: u32 = 12000118;
const TRADE_START: u16 = 0x0A0F;
const EVENT_END: u16 = 0x05DD;
const TRADE_CANCEL: [u8; 2] = [0x0A, 0x16];

#[test]
fn registry_holds_every_trash_can() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    let all = [
        (12000000, "Script.M10001000.S12000000"),
        (12000001, "Script.M10014000.S12000001"),
        (12000002, "Script.M10020000.S12000002"),
        (12000003, "Script.M10022000.S12000003"),
        (12000004, "Script.M10022000.S12000004"),
        (12000020, "Script.M10031000.S12000020"),
        (12000053, "Script.M10031000.S12000053"),
        (12000054, "Script.M10035000.S12000054"),
        (12000055, "Script.M10046000.S12000055"),
        (12000056, "Script.M10046000.S12000056"),
        (12000057, "Script.M10015000.S12000057"),
        (12000058, "Script.M10004000.S12000058"),
        (12000059, "Script.M10017000.S12000059"),
        (12000060, "Script.M10017000.S12000060"),
        (12000064, "Script.M10017000.S12000064"),
        (12000061, "Script.M10032000.S12000061"),
        (12000062, "Script.M10032000.S12000062"),
        (12000063, "Script.M10032000.S12000063"),
        (12000067, "Script.M10025000.S12000067"),
        (12000068, "Script.M10030000.S12000068"),
        (12000077, "Script.M10034000.S12000077"),
        (12000078, "Script.M10002000.S12000078"),
        (12000091, "Script.M10050000.S12000091"),
        (12000092, "Script.M10049000.S12000092"),
        (12000093, "Script.M10049000.S12000093"),
        (12000094, "Script.M10051000.S12000094"),
        (12000095, "Script.M10061000.S12000095"),
        (12000115, "Script.M10056000.S12000115"),
        (12000118, "Script.M10057000.S12000118"),
        (12000119, "Script.M10057000.S12000119"),
        (12000120, "Script.M10057000.S12000120"),
        (12000121, "Script.M10057000.S12000121"),
        (12000122, "Script.M10057000.S12000122"),
        (12000123, "Script.M10057000.S12000123"),
        (12000124, "Script.M10057000.S12000124"),
        (12000125, "Script.M10057000.S12000125"),
        (12000126, "Script.M10057000.S12000126"),
        (12000127, "Script.M10057000.S12000127"),
        (12000128, "Script.M10057000.S12000128"),
        (12000129, "Script.M10057000.S12000129"),
        (12000138, "Script.M10062000.S12000138"),
        (12000139, "Script.M10062000.S12000139"),
        (12000140, "Script.M10062000.S12000140"),
        (12000141, "Script.M10062000.S12000141"),
        (12000142, "Script.M10062000.S12000142"),
        (12000143, "Script.M10062000.S12000143"),
        (12000144, "Script.M10062000.S12000144"),
        (12000145, "Script.M10062000.S12000145"),
        (12000146, "Script.M10062000.S12000146"),
        (12000147, "Script.M10062000.S12000147"),
        (12000148, "Script.M10062000.S12000148"),
        (12000149, "Script.M10062000.S12000149"),
    ];
    assert_eq!(EVENTS.len(), all.len());
    for (id, name) in all {
        assert_eq!(r.get(id).unwrap().name, name, "{id}");
    }
}

fn disposition(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["Disposition"])
}

fn a_flag<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) -> bool {
    s.step(|w| w.pc(k).unwrap().a_mask.test_flag(f))
}

/// A PC that has used a bin before, with the fame and level that open the Momo quest.
fn veteran(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(World_01::UsedTrashCan, true);
        pc.set_fame(10);
        pc.set_level(20);
    });
}

/// The first use sets the flag, explains the bin on "View" and opens the trade window; a cancelled trade ends the
/// event without counting a use.
#[tokio::test]
async fn first_use_explains_then_opens_the_trade() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "trash_first").await;
    let k = a.key(&s);
    a.activate(&s, BIN).await;
    assert!(flag(&s, k, World_01::UsedTrashCan));
    has(&a.select(1).await, TRADE_START);
    has(&a.reply(&TRADE_CANCEL).await, EVENT_END);
    assert_eq!(disposition(&s, k), 0);
    s.stop().await;
}

/// An out-of-range menu answer ends the first use without a trade window.
#[tokio::test]
async fn first_use_any_other_answer_ends() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "trash_odd").await;
    a.activate(&s, BIN).await;
    let got = a.select(9).await;
    has(&got, EVENT_END);
    assert!(!ops(&got).contains(&TRADE_START));
    s.stop().await;
}

/// A later use counts toward the disposition and opens the trade window straight away.
#[tokio::test]
async fn later_use_opens_the_trade() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "trash_again").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(World_01::UsedTrashCan, true));
    has(&a.activate(&s, BIN).await, TRADE_START);
    assert_eq!(disposition(&s, k), 1);
    has(&a.reply(&TRADE_CANCEL).await, EVENT_END);
    s.stop().await;
}

/// A veteran hears the crying once: the quest starts and no trade window opens.
#[tokio::test]
async fn veteran_starts_the_momo_quest() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "trash_momo").await;
    let k = a.key(&s);
    veteran(&s, k);
    let got = a.activate(&s, BIN).await;
    assert!(a_flag(&s, k, Neko_01::MomokoQuestStarted));
    assert!(!ops(&got).contains(&TRADE_START));
    assert_eq!(disposition(&s, k), 0);
    s.stop().await;
}

/// The whiskers turn up by chance once; after that the bin never hands out another pair.
#[tokio::test]
async fn whiskers_come_only_once() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "trash_whisk").await;
    let k = a.key(&s);
    veteran(&s, k);
    s.step(|w| w.pc_mut(k).unwrap().a_mask.set_flag(Neko_01::MomokoQuestStarted, true));
    // a 9 in 99 chance per use: 150 tries miss with a chance below one in a million
    for _ in 0..150 {
        a.activate(&s, BIN).await;
        a.reply(&TRADE_CANCEL).await;
        if a_flag(&s, k, Neko_01::GotUnknownWhiskers) {
            break;
        }
    }
    assert!(a_flag(&s, k, Neko_01::GotUnknownWhiskers));
    assert_eq!(s.step(|w| count(w, k, WHISKERS)), 1);
    // the whiskers leave the bag (traded or dropped); further uses give nothing
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(WHISKERS, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
    for _ in 0..30 {
        a.activate(&s, BIN).await;
        a.reply(&TRADE_CANCEL).await;
    }
    assert_eq!(s.step(|w| count(w, k, WHISKERS)), 0);
    s.stop().await;
}

/// With the recovery method known, the bin gives back Momo's heart once and opens no trade window.
#[tokio::test]
async fn momo_heart_comes_back_once() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "trash_heart").await;
    let k = a.key(&s);
    veteran(&s, k);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.a_mask.set_flag(Neko_06::AnzuQuestStarted, true);
        pc.a_mask.set_flag(Neko_01::MomokoQuestDone, true);
        pc.c_mask.set_flag(Neko_06::LearnedRecoveryMethod, true);
    });
    let got = a.activate(&s, BIN).await;
    assert!(flag(&s, k, Neko_06::GotMomokoShard));
    assert!(!ops(&got).contains(&TRADE_START));
    // the next use is an ordinary discard
    has(&a.activate(&s, BIN).await, TRADE_START);
    s.stop().await;
}
