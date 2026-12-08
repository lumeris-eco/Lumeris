//! Step Desert and the Tower of Light: Master D's Infinite Corridor fee and the homesick boy on the real server
//! (gold, flag and warp paths).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{BSHCFlags, JLFlags, LightTower};
use lumeris_scripts_fields::step_desert_10042000_step_desert_1::EVENTS;
use support::*;

const MASTER_D: u32 = 11000539;
const HOMESICK_BOY: u32 = 11000874;
const FLOOR_11: u32 = 20070010;
const PRINCESS: u32 = 11000749;
const RIGHT_SPOT_1: u32 = 12001091;
const LEFT_SPOT_1: u32 = 12001094;
const RIGHT_EARRING: u32 = 10013600;
const LEFT_EARRING: u32 = 10013650;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[FLOOR_11]).await
}

fn gold(s: &TestServer, k: ActorKey) -> i64 {
    s.step(|w| w.pc(k).unwrap().gold())
}

fn map(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().map_id)
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (MASTER_D, "Script.M10042000.S11000539"),
        (HOMESICK_BOY, "Script.M10070000.S11000874"),
        (11000876, "Script.M20146000.S11000876"),
        (11000863, "Script.M20146000.S11000863"),
        (12000152, "Script.M20146000.S12000152"),
        (11000875, "Script.M20163000.S11000875"),
        (11001257, "Script.M20163000.S11001257"),
        (12000153, "Script.M20163000.S12000153"),
        (11000777, "Script.M10069000.S11000777"),
        (11000749, "Script.M20112000.S11000749"),
        (12001091, "Script.M20112000.S12001091"),
        (12001092, "Script.M20112000.S12001092"),
        (12001093, "Script.M20112000.S12001093"),
        (12001094, "Script.M20112000.S12001094"),
        (12001095, "Script.M20112000.S12001095"),
        (12001096, "Script.M20112000.S12001096"),
        (11000094, "Script.M10019000.S11000094"),
        (12002014, "Script.M10001000.S12002014"),
        (12000066, "Script.M10019000.S12000066"),
        (11000114, "Script.M10019100.S11000114"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
    assert_eq!(EVENTS.len(), 20);
}

/// Opens Master D's fee menu for floor 11 (5000 gold).
async fn to_floor_11_fee(s: &TestServer, a: &mut Player) -> ActorKey {
    let k = a.key(s);
    a.activate(s, MASTER_D).await;
    assert!(flag(s, k, JLFlags::TalkedToMasterD));
    a.select(1).await;
    a.select(2).await;
    k
}

#[tokio::test]
async fn master_d_takes_the_fee_and_warps_to_floor_11() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(6000));
    to_floor_11_fee(&s, &mut a).await;
    a.select(2).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == FLOOR_11).await;
    assert_eq!(gold(&s, k), 1000);
    s.stop().await;
}

#[tokio::test]
async fn master_d_forget_it_keeps_the_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(6000));
    to_floor_11_fee(&s, &mut a).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!((gold(&s, k), map(&s, k)), (6000, FIXTURE_MAP));
    s.stop().await;
}

/// Gold spent while the fee menu is open is not taken again and opens no floor.
#[tokio::test]
async fn master_d_rechecks_the_gold_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(6000));
    to_floor_11_fee(&s, &mut a).await;
    s.step(|w| w.pc_mut(k).unwrap().set_gold(100));
    has(&a.select(2).await, 0x05DD);
    assert_eq!((gold(&s, k), map(&s, k)), (100, FIXTURE_MAP));
    s.stop().await;
}

/// security: a skill point taken while the menu is open is not granted twice.
#[tokio::test]
async fn homesick_boy_grants_one_skill_point_only() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(LightTower::PocketWatchGiven, true));
    let before = s.step(|w| w.pc(k).unwrap().skill_point());
    a.activate(&s, HOMESICK_BOY).await;
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(LightTower::ChoseExpertJob, true));
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().skill_point()), before);
    assert!(!flag(&s, k, LightTower::ChoseBasicJob));
    s.stop().await;
}

#[tokio::test]
async fn homesick_boy_gives_the_basic_skill_point_to_a_novice() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(LightTower::PocketWatchGiven, true));
    let before = s.step(|w| w.pc(k).unwrap().skill_point());
    a.activate(&s, HOMESICK_BOY).await;
    a.select(2).await;
    wait_until(&s, 4000, |w| w.pc(k).unwrap().skill_point() == before + 1).await;
    assert!(flag(&s, k, LightTower::ChoseBasicJob));
    s.stop().await;
}

/// Starts the earring search with both earrings at spot 1 and picks both up.
async fn find_both_earrings(s: &TestServer, a: &mut Player) -> ActorKey {
    let k = a.key(s);
    s.step(|w| {
        let m = &mut w.pc_mut(k).unwrap().c_mask;
        for f in [BSHCFlags::EarringSearchStarted, BSHCFlags::RightEarringSpot1, BSHCFlags::LeftEarringSpot1] {
            m.set_flag(f, true);
        }
    });
    a.activate(s, RIGHT_SPOT_1).await;
    a.activate(s, LEFT_SPOT_1).await;
    assert_eq!(s.step(|w| (count(w, k, RIGHT_EARRING), count(w, k, LEFT_EARRING))), (1, 1));
    k
}

/// Removes one `id`, as a trade or a shop sale would.
fn trade_away(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        let slot = p.inventory.get_item_by(id, SearchType::ItemId).unwrap().slot;
        p.inventory.delete_item(slot, 1, &lumeris_db::gd().items.items);
    });
}

/// security: earrings traded away and then reported lost stay found, so the spots hand out no second pair.
#[tokio::test]
async fn lost_earrings_are_not_handed_out_again() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = find_both_earrings(&s, &mut a).await;
    trade_away(&s, k, RIGHT_EARRING);
    trade_away(&s, k, LEFT_EARRING);
    a.activate(&s, PRINCESS).await;
    a.select(1).await;
    a.select(2).await;
    assert!(flag(&s, k, BSHCFlags::FoundRightEarring) && flag(&s, k, BSHCFlags::FoundLeftEarring));
    assert!(flag(&s, k, BSHCFlags::EarringSearchStarted));
    // talk again (a fresh search would hide the pair at spot 1, 2 or 3), then search every spot that can be chosen
    a.activate(&s, PRINCESS).await;
    a.select(2).await;
    for spot in [RIGHT_SPOT_1, RIGHT_SPOT_1 + 1, RIGHT_SPOT_1 + 2, LEFT_SPOT_1, LEFT_SPOT_1 + 1, LEFT_SPOT_1 + 2] {
        a.activate(&s, spot).await;
    }
    assert_eq!(s.step(|w| (count(w, k, RIGHT_EARRING), count(w, k, LEFT_EARRING))), (0, 0));
    s.stop().await;
}

/// "Lost them!" with one earring still held takes it back and its spot hands it out again; the traded one stays found.
#[tokio::test]
async fn lost_earring_still_held_can_be_found_again() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = find_both_earrings(&s, &mut a).await;
    trade_away(&s, k, LEFT_EARRING);
    a.activate(&s, PRINCESS).await;
    a.select(1).await;
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, RIGHT_EARRING)), 0);
    assert!(!flag(&s, k, BSHCFlags::FoundRightEarring) && flag(&s, k, BSHCFlags::FoundLeftEarring));
    a.activate(&s, RIGHT_SPOT_1).await;
    a.activate(&s, LEFT_SPOT_1).await;
    assert_eq!(s.step(|w| (count(w, k, RIGHT_EARRING), count(w, k, LEFT_EARRING))), (1, 0));
    s.stop().await;
}

/// Handing both earrings over takes them and ends the search.
#[tokio::test]
async fn princess_takes_both_earrings_and_ends_the_search() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "hank").await;
    let k = find_both_earrings(&s, &mut a).await;
    a.activate(&s, PRINCESS).await;
    a.select(1).await;
    assert_eq!(s.step(|w| (count(w, k, RIGHT_EARRING), count(w, k, LEFT_EARRING))), (0, 0));
    assert!(!flag(&s, k, BSHCFlags::EarringSearchStarted) && !flag(&s, k, BSHCFlags::FoundRightEarring));
    s.stop().await;
}

/// A fresh search hides each earring at spot 1, 2 or 3; spot 3 is drawn too.
#[tokio::test]
async fn princess_can_hide_an_earring_at_spot_three() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ivan").await;
    let k = a.key(&s);
    let spots = [
        BSHCFlags::RightEarringSpot1,
        BSHCFlags::RightEarringSpot2,
        BSHCFlags::RightEarringSpot3,
        BSHCFlags::LeftEarringSpot1,
        BSHCFlags::LeftEarringSpot2,
        BSHCFlags::LeftEarringSpot3,
    ];
    let mut third = false;
    // each talk misses spot 3 on both sides with chance 4/9, so 60 talks all missing it is about 1e-21
    for _ in 0..60 {
        s.step(|w| {
            let m = &mut w.pc_mut(k).unwrap().c_mask;
            m.set_flag(BSHCFlags::EarringSearchStarted, false);
            for f in spots {
                m.set_flag(f, false);
            }
        });
        a.activate(&s, PRINCESS).await;
        wait_until(&s, 4000, |w| {
            let m = &w.pc(k).unwrap().c_mask;
            spots.iter().filter(|f| m.test_flag(**f)).count() == 2
        })
        .await;
        if flag(&s, k, BSHCFlags::RightEarringSpot3) || flag(&s, k, BSHCFlags::LeftEarringSpot3) {
            third = true;
            break;
        }
    }
    assert!(third);
    s.stop().await;
}
