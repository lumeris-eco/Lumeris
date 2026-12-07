//! Black Hain Hair Salon: its gift, gold and ticket paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::PcGender;
use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Acropolisut_01;
use lumeris_scripts_acropolis::agopolis_city_uptown_8::EVENTS;
use support::*;

const SALON: u32 = 11000411;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// A male PC with the given hair style and gold; `visited` marks the first talk as done.
fn customer(s: &TestServer, k: ActorKey, style: u16, gold: i64, visited: bool) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.gender = PcGender::Male;
        pc.set_hair_style(style);
        pc.set_wig(0);
        pc.set_gold(gold);
        pc.c_mask.set_flag(Acropolisut_01::TalkedToHairSalon, visited);
    });
}

fn look(s: &TestServer, k: ActorKey) -> (u16, u16, i64) {
    s.step(|w| {
        let pc = w.pc(k).unwrap();
        (pc.hair_style(), pc.wig(), pc.gold())
    })
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (18001907, "Script.M10023000.S18001907"),
        (18001787, "Script.M10023000.S18001787"),
        (13000071, "Script.M10023000.S13000071"),
        (13000061, "Script.M10023000.S13000061"),
        (13000076, "Script.M10023000.S13000076"),
        (SALON, "Script.M10023000.S11000411"),
        (18000151, "Script.M10023000.S18000151"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn first_visit_gives_one_hair_color() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    customer(&s, k, 0, 0, false);
    has(&a.activate(&s, SALON).await, 0x05DD);
    let colors = s.step(|w| (10031301..=10031312).map(|id| count(w, k, id)).sum::<u32>());
    assert_eq!(colors, 1);
    assert!(flag(&s, k, Acropolisut_01::TalkedToHairSalon));
    // the second talk gives nothing more
    a.activate(&s, SALON).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| (10031301..=10031312).map(|id| count(w, k, id)).sum::<u32>()), 1);
    s.stop().await;
}

#[tokio::test]
async fn paid_cut_gives_a_buzz_cut() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    customer(&s, k, 0, 5000, true);
    a.activate(&s, SALON).await;
    a.select(1).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(look(&s, k), (4, 255, 2000));
    s.stop().await;
}

#[tokio::test]
async fn paid_styling_changes_the_style() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    customer(&s, k, 0, 12000, true);
    a.activate(&s, SALON).await;
    a.select(1).await;
    a.select(2).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(look(&s, k), (5, 255, 2000));
    s.stop().await;
}

/// security: gold spent while the last menu is open buys no cut.
#[tokio::test]
async fn cut_needs_the_gold_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    customer(&s, k, 0, 5000, true);
    a.activate(&s, SALON).await;
    a.select(1).await;
    a.select(1).await;
    s.step(|w| w.pc_mut(k).unwrap().set_gold(1000));
    has(&a.select(1).await, 0x05DD);
    assert_eq!(look(&s, k), (0, 0, 1000));
    s.stop().await;
}

#[tokio::test]
async fn ticket_is_used_up_for_its_style() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let Some(hair) =
        lumeris_db::gd().items.hairs.hairs().iter().find(|h| h.gender == 0 || h.gender == 2).cloned()
    else {
        return;
    };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    customer(&s, k, 0, 0, true);
    give(&s, k, hair.item_id, 1);
    a.activate(&s, SALON).await;
    a.select(2).await;
    a.select(2).await;
    has(&a.select(2).await, 0x05DD);
    let wig = if hair.hair_wig <= 0 { 255 } else { hair.hair_wig as u16 };
    assert_eq!(look(&s, k), (hair.hair_style as u16, wig, 0));
    assert_eq!(s.step(|w| count(w, k, hair.item_id)), 0);
    s.stop().await;
}

/// security: a ticket dropped before the confirmation gives no new style.
#[tokio::test]
async fn dropped_ticket_gives_no_style() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let Some(hair) =
        lumeris_db::gd().items.hairs.hairs().iter().find(|h| h.gender == 0 || h.gender == 2).cloned()
    else {
        return;
    };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    customer(&s, k, 0, 0, true);
    give(&s, k, hair.item_id, 1);
    a.activate(&s, SALON).await;
    a.select(2).await;
    a.select(2).await;
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(hair.item_id, lumeris_db::item::SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
    a.select(2).await;
    assert_eq!(look(&s, k), (0, 0, 0));
    s.stop().await;
}

#[tokio::test]
async fn women_are_turned_away() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    customer(&s, k, 0, 0, false);
    s.step(|w| w.pc_mut(k).unwrap().gender = PcGender::Female);
    has(&a.activate(&s, SALON).await, 0x05DD);
    assert!(!flag(&s, k, Acropolisut_01::TalkedToHairSalon));
    s.stop().await;
}

const BAU: u32 = 18001787;
const POTIONS: [u32; 3] = [10000103, 10000102, 10000108];
const MILK: u32 = 10001351;
const BAU_STAMP: u32 = 10063701;

fn set_sub(s: &TestServer, k: ActorKey, sub: i32) {
    s.step(|w| w.pc_mut(k).unwrap().c_int["Tutorial_SubStep"] = sub);
}

fn sub(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["Tutorial_SubStep"])
}

/// security: Amis resetting the sub step to 1 lets Bau's request be accepted again, but the potions come once.
#[tokio::test]
async fn bau_potions_come_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    set_sub(&s, k, 1);
    a.activate(&s, BAU).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| POTIONS.map(|id| count(w, k, id))), [10, 10, 10]);
    assert_eq!(sub(&s, k), 2);
    // what Amis does for a graduate on every talk
    set_sub(&s, k, 1);
    a.activate(&s, BAU).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| POTIONS.map(|id| count(w, k, id))), [10, 10, 10]);
    assert_eq!(sub(&s, k), 2);
    s.stop().await;
}

/// security: one Milk gives one Bau Stamp, however often the sub step is reset; the step still moves to 3.
#[tokio::test]
async fn bau_stamp_comes_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    give(&s, k, MILK, 1);
    set_sub(&s, k, 2);
    a.activate(&s, BAU).await;
    assert_eq!(s.step(|w| count(w, k, BAU_STAMP)), 1);
    assert_eq!(sub(&s, k), 3);
    set_sub(&s, k, 2);
    a.activate(&s, BAU).await;
    assert_eq!(s.step(|w| count(w, k, BAU_STAMP)), 1);
    assert_eq!(sub(&s, k), 3);
    s.stop().await;
}
