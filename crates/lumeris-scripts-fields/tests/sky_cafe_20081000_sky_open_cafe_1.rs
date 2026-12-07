//! Sky Open Cafe: the Mysterious Maid, Quest Reception Ciel and the Warp Event on the real server (letter, pass and
//! quest paths).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_db::quest::{QUEST_STATUS_FAILED, QUEST_STATUS_OPEN, Quest};
use lumeris_scripts_fields::sky_cafe_20081000_sky_open_cafe_1::EVENTS;
use support::*;

const MAID: u32 = 11001020;
const CIEL: u32 = 11001017;
const WARP: u32 = 11001019;

const VALENTINE_LETTER: u32 = 10020779;
const MANAGER_LETTER: u32 = 10020785;
const MIDSUMMER_LETTER: u32 = 10020788;
const ARMORY_PASS: u32 = 10021000;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

fn look(s: &TestServer, k: ActorKey) -> (u16, u16) {
    s.step(|w| {
        let p = w.pc(k).unwrap();
        (p.hair_style(), p.wig())
    })
}

fn lv90(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["LV90_Weapon"])
}

fn set_quest(s: &TestServer, k: ActorKey, id: u32, status: u8) {
    s.step(|w| w.pc_mut(k).unwrap().quest = Some(Quest { id, status, ..Quest::default() }));
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (MAID, "Script.M20081000.S11001020"),
        (CIEL, "Script.M20081000.S11001017"),
        (12001069, "Script.M20081000.S12001069"),
        (11001018, "Script.空中之咖啡室輪舵"),
        (WARP, "Script.M20081000.S11001019"),
        (11000166, "Script.M10046000.S11000166"),
        (11000167, "Script.M10046000.S11000167"),
        (11000379, "Script.M10046000.S11000379"),
        (11000429, "Script.M10046000.S11000429"),
        (11000165, "Script.M10046000.S11000165"),
        (11000378, "Script.M10046000.S11000378"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn maid_trades_a_letter_for_its_style() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "maid_ok").await;
    let k = a.key(&s);
    give(&s, k, VALENTINE_LETTER, 2);
    a.activate(&s, MAID).await;
    a.select(11).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(look(&s, k), (40, 50));
    assert_eq!(s.step(|w| count(w, k, VALENTINE_LETTER)), 1);
    s.stop().await;
}

/// security: the second Manager style takes the Manager Letter the menu checked.
#[tokio::test]
async fn maid_manager_caring_short_takes_the_manager_letter() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "maid_mgr").await;
    let k = a.key(&s);
    give(&s, k, MANAGER_LETTER, 1);
    a.activate(&s, MAID).await;
    a.select(6).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(look(&s, k), (48, 255));
    assert_eq!(s.step(|w| count(w, k, MANAGER_LETTER)), 0);
    s.stop().await;
}

/// security: a letter dropped while the style menu is open changes nothing.
#[tokio::test]
async fn maid_restyles_nothing_without_the_letter() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "maid_drop").await;
    let k = a.key(&s);
    let before = look(&s, k);
    give(&s, k, VALENTINE_LETTER, 1);
    a.activate(&s, MAID).await;
    a.select(11).await;
    drop_all(&s, k, VALENTINE_LETTER);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(look(&s, k), before);
    s.stop().await;
}

#[tokio::test]
async fn maid_midsummer_is_female_only() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "maid_male").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().gender = lumeris_db::global::PcGender::Male);
    let before = look(&s, k);
    give(&s, k, MIDSUMMER_LETTER, 1);
    a.activate(&s, MAID).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(look(&s, k), before);
    assert_eq!(s.step(|w| count(w, k, MIDSUMMER_LETTER)), 1);
    s.stop().await;
}

#[tokio::test]
async fn ciel_takes_the_armory_pass_for_the_weapon_quest() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ciel_ok").await;
    let k = a.key(&s);
    give(&s, k, ARMORY_PASS, 1);
    s.step(|w| w.pc_mut(k).unwrap().c_int["LV90_Weapon"] = 5);
    a.activate(&s, CIEL).await;
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, ARMORY_PASS)), 0);
    assert_eq!(lv90(&s, k), 0);
    s.stop().await;
}

/// security: a pass dropped while the menu is open starts nothing.
#[tokio::test]
async fn ciel_needs_the_pass_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ciel_drop").await;
    let k = a.key(&s);
    give(&s, k, ARMORY_PASS, 1);
    s.step(|w| w.pc_mut(k).unwrap().c_int["LV90_Weapon"] = 5);
    a.activate(&s, CIEL).await;
    drop_all(&s, k, ARMORY_PASS);
    has(&a.select(2).await, 0x05DD);
    assert_eq!(lv90(&s, k), 5);
    assert!(s.step(|w| w.pc(k).unwrap().quest.is_none()));
    s.stop().await;
}

#[tokio::test]
async fn ciel_refuses_the_pass_with_a_quest_running() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ciel_busy").await;
    let k = a.key(&s);
    give(&s, k, ARMORY_PASS, 1);
    set_quest(&s, k, 26500002, QUEST_STATUS_OPEN);
    a.activate(&s, CIEL).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ARMORY_PASS)), 1);
    s.stop().await;
}

#[tokio::test]
async fn ciel_cafe_dungeon_needs_net_cafe_benefits() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ciel_nc").await;
    a.activate(&s, CIEL).await;
    let got = a.select(1).await;
    has(&got, 0x05DD);
    s.stop().await;
}

#[tokio::test]
async fn warp_event_without_a_quest_ends() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "warp_none").await;
    has(&a.activate(&s, WARP).await, 0x05DD);
    s.stop().await;
}

/// The Lv90 weapon ruins are created once per quest: with the counter set, nothing is created.
#[tokio::test]
async fn warp_event_creates_the_weapon_ruins_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "warp_once").await;
    let k = a.key(&s);
    set_quest(&s, k, 26500002, QUEST_STATUS_OPEN);
    s.step(|w| w.pc_mut(k).unwrap().c_int["LV90_Weapon"] = 1);
    has(&a.activate(&s, WARP).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().dungeon_id), 0);
    assert_eq!(lv90(&s, k), 1);
    s.stop().await;
}

#[tokio::test]
async fn warp_event_needs_an_open_quest() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "warp_failed").await;
    let k = a.key(&s);
    set_quest(&s, k, 26500002, QUEST_STATUS_FAILED);
    has(&a.activate(&s, WARP).await, 0x05DD);
    assert_eq!(lv90(&s, k), 0);
    s.stop().await;
}
