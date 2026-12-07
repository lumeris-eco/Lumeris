//! The Appraiser NPCs: registry, first-talk introduction and the appraisal paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::World_01;
use lumeris_scripts_misc::npc_appraiser::EVENTS;
use support::*;

const APPRAISER: u32 = 11000455;
const ITEM: u32 = 10008900;

#[test]
fn registry_holds_every_appraiser() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11000455, "Script.M10025000.S11000455"),
        (11000452, "Script.M10046000.S11000452"),
        (11000453, "Script.M10001000.S11000453"),
        (11000458, "Script.M10014000.S11000458"),
        (11000457, "Script.M10031000.S11000457"),
        (11000693, "Script.M30011005.S11000693"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
    assert_eq!(EVENTS.len(), 6);
}

/// Gives one unidentified `ITEM`.
fn give_unidentified(s: &TestServer, k: ActorKey) {
    give(s, k, ITEM, 1);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        let slot = pc.inventory.get_item_by(ITEM, SearchType::ItemId).unwrap().slot;
        pc.inventory.get_item_mut(slot).unwrap().identified = 0;
    });
}

fn identified(s: &TestServer, k: ActorKey) -> Option<u8> {
    s.step(|w| {
        w.pc(k).unwrap().inventory.get_item_by(ITEM, SearchType::ItemId).map(|it| it.identified)
    })
}

#[tokio::test]
async fn first_talk_introduces_and_does_not_appraise() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "appr_first").await;
    let k = a.key(&s);
    give_unidentified(&s, k);
    a.activate(&s, APPRAISER).await;
    assert!(flag(&s, k, World_01::TalkedToAppraiser));
    assert_eq!(identified(&s, k), Some(0));
    s.stop().await;
}

#[tokio::test]
async fn appraises_the_chosen_item() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "appr_ok").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(World_01::TalkedToAppraiser, true));
    give_unidentified(&s, k);
    a.activate(&s, APPRAISER).await;
    a.select(1).await;
    assert_eq!(identified(&s, k), Some(1));
    s.stop().await;
}

/// security: a reply past the list appraises nothing.
#[tokio::test]
async fn out_of_range_choice_appraises_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "appr_range").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(World_01::TalkedToAppraiser, true));
    give_unidentified(&s, k);
    a.activate(&s, APPRAISER).await;
    a.select(9).await;
    assert_eq!(identified(&s, k), Some(0));
    s.stop().await;
}

/// security: an item that leaves the inventory during the menu is not appraised, and nothing else is.
#[tokio::test]
async fn item_gone_mid_dialog_appraises_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "appr_gone").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(World_01::TalkedToAppraiser, true));
    give_unidentified(&s, k);
    a.activate(&s, APPRAISER).await;
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(ITEM, SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
    a.select(1).await;
    assert_eq!(identified(&s, k), None);
    s.stop().await;
}
