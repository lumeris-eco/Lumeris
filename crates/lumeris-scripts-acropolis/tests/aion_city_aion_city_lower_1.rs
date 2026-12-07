//! Iron City lower floor: Arus's Lover flag paths and the curse-breaking refusal on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Lv85Clothes;
use lumeris_scripts_acropolis::aion_city_aion_city_lower_1::{CURSED_ARMORS, EVENTS};
use support::*;

const LOVER: u32 = 11000282;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn map_of(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().map_id)
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11000275, "Script.M30011004.S11000275"),
        (11000274, "Script.M30011004.S11000274"),
        (11000271, "Script.M30010004.S11000271"),
        (11000591, "Script.M30010004.S11000591"),
        (11000280, "Script.M30021002.S11000280"),
        (LOVER, "Script.M30071000.S11000282"),
        (11000313, "Script.M10066000.S11000313"),
        (11000326, "Script.M10066000.S11000326"),
        (11000384, "Script.M10066000.S11000384"),
        (11000900, "Script.M10066000.S11000900"),
        (11000318, "Script.M10066000.S11000318"),
        (11000322, "Script.M10066000.S11000322"),
        (11000803, "Script.M10066000.S11000803"),
        (11000321, "Script.M10066000.S11000321"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn lover_hears_about_the_curse_with_a_cursed_armor() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, Lv85Clothes::TalkedToArus);
    give(&s, k, CURSED_ARMORS[3], 1);
    let got = a.activate(&s, LOVER).await;
    has(&got, 0x03F7);
    assert!(flag(&s, k, Lv85Clothes::TalkedToArusLover));
    // the menu follows; "Nothing" ends the talk
    has(&a.select(1).await, 0x05DD);
    s.stop().await;
}

#[tokio::test]
async fn lover_ignores_a_pc_without_a_cursed_armor() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, Lv85Clothes::TalkedToArus);
    has(&a.activate(&s, LOVER).await, 0x05DD);
    assert!(!flag(&s, k, Lv85Clothes::TalkedToArusLover));
    s.stop().await;
}

#[tokio::test]
async fn lover_closes_the_quest_once_the_curse_is_lifted() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, Lv85Clothes::TalkedToArusLover);
    set(&s, k, Lv85Clothes::CurseLifted);
    has(&a.activate(&s, LOVER).await, 0x05DD);
    assert!(flag(&s, k, Lv85Clothes::QuestDone));
    s.stop().await;
}

/// A cursed armor carried in the bag instead of worn does not open the curse-breaking instance.
#[tokio::test]
async fn lover_refuses_an_armor_that_is_not_worn() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set(&s, k, Lv85Clothes::TalkedToArusLover);
    give(&s, k, CURSED_ARMORS[0], 1);
    let before = map_of(&s, k);
    a.activate(&s, LOVER).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(map_of(&s, k), before);
    assert_eq!(s.step(|w| w.pc(k).unwrap().c_int["LV85_Clothes_Map"]), 0);
    s.stop().await;
}
