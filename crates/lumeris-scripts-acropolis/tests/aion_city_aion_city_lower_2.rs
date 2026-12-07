//! Iron City lower town scenarios: the Tonka craftsman's daily flying garden part and the smithy's rare-metal armor run
//! on the real server. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_map_core::pc::today;
use lumeris_scripts::flags::FKTBJ;
use lumeris_scripts_acropolis::aion_city_aion_city_lower_2::{
    CATALYST, DEMON_IRON, EVENTS, FLAME_BODY_ARMOR, FLAME_IRON, GARDEN_BASE, GARDEN_ENGINE, GARDEN_WINCH, MIRROR_IRON,
    STEERING_WHEEL, TONKA_CRAFTSMAN, WEAPON_SMITHY_CLERK,
};
use support::*;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// The part and flag handed out today, none at the weekend.
fn todays_part() -> Option<(u32, FKTBJ)> {
    match today("%w").as_str() {
        "1" => Some((GARDEN_WINCH, FKTBJ::GotGardenGear)),
        "2" => Some((STEERING_WHEEL, FKTBJ::GotHelm)),
        "3" => Some((CATALYST, FKTBJ::GotCatalyst)),
        "4" => Some((GARDEN_ENGINE, FKTBJ::GotGardenEngine)),
        "5" => Some((GARDEN_BASE, FKTBJ::GotGardenBase)),
        _ => None,
    }
}

#[tokio::test]
async fn tonka_turns_away_a_weak_pc() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    has(&a.activate(&s, TONKA_CRAFTSMAN.id).await, 0x05DD);
    assert!(!s.step(|w| w.pc(k).unwrap().c_mask.test("AYE", 0x100000)), "no claim permission");
    assert!(s.step(|w| held(w, k)).is_empty());
    s.stop().await;
}

#[tokio::test]
async fn tonka_gives_todays_part_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.set_level(30);
        pc.set_fame(10);
    });
    a.activate(&s, TONKA_CRAFTSMAN.id).await;
    has(&a.select(1).await, 0x05DD);
    assert!(s.step(|w| w.pc(k).unwrap().c_mask.test("AYE", 0x100000)), "claim permission set");
    let a_flag = |f: FKTBJ| s.step(|w| w.pc(k).unwrap().a_mask.test_flag(f));
    match todays_part() {
        Some((item, f)) => {
            assert_eq!(s.step(|w| count(w, k, item)), 1);
            assert!(a_flag(f));
        }
        None => assert!(s.step(|w| held(w, k)).is_empty(), "nothing at the weekend"),
    }
    // a second claim the same day gives nothing more
    a.activate(&s, TONKA_CRAFTSMAN.id).await;
    has(&a.select(1).await, 0x05DD);
    assert!(s.step(|w| held(w, k)).len() <= 1);
    s.stop().await;
}

#[tokio::test]
async fn smithy_forges_flame_armor_from_ten_metals() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    give(&s, k, FLAME_IRON, 10);
    give(&s, k, DEMON_IRON, 1);
    give(&s, k, MIRROR_IRON, 1);
    a.activate(&s, WEAPON_SMITHY_CLERK.id).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, FLAME_IRON), count(w, k, FLAME_BODY_ARMOR))), (0, 1));
    s.stop().await;
}

#[tokio::test]
async fn smithy_gives_nothing_when_the_metal_leaves_during_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    give(&s, k, FLAME_IRON, 10);
    give(&s, k, DEMON_IRON, 1);
    give(&s, k, MIRROR_IRON, 1);
    a.activate(&s, WEAPON_SMITHY_CLERK.id).await;
    a.select(1).await;
    // one Flame Iron is dropped while the armor menu is open
    s.step(|w| {
        let slot = w
            .pc(k)
            .unwrap()
            .inventory
            .bags_in_slot_order()
            .flat_map(|(_, b)| b)
            .find(|i| i.id == FLAME_IRON)
            .unwrap()
            .slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, FLAME_IRON), count(w, k, FLAME_BODY_ARMOR))), (9, 0));
    s.stop().await;
}
