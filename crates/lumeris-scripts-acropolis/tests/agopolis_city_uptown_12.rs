//! Nibelnoth Hair Salon and the Uptown request board: their gift, gold, ticket and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::{PcGender, PcJob};
use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::{Acropolisut_01, Sinker};
use lumeris_scripts_acropolis::agopolis_city_uptown_12::EVENTS;
use support::*;

const SALON: u32 = 11000115;
const BOARD: u32 = 12002072;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// A female PC with the given hair style and gold; `visited` marks the first talk as done.
fn customer(s: &TestServer, k: ActorKey, style: u16, gold: i64, visited: bool) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.gender = PcGender::Female;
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

fn women_ticket() -> Option<lumeris_db::item::hair::Hair> {
    lumeris_db::gd().items.hairs.hairs().iter().find(|h| h.gender == 1 || h.gender == 2).cloned()
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (SALON, "Script.M10023000.S11000115"),
        (12001040, "Script.M10023000.S12001040"),
        (12001041, "Script.M10023000.S12001041"),
        (13000028, "Script.M10023000.S13000028"),
        (11000072, "Script.M10023000.S11000072"),
        (11000073, "Script.M10023000.S11000073"),
        (BOARD, "Script.M10023000.S12002072"),
        (13000154, "Script.M10023000.S13000154"),
        (13000015, "Script.M10023000.S13000015"),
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
    let colors = || s.step(|w| (10031301..=10031312).map(|id| count(w, k, id)).sum::<u32>());
    assert_eq!(colors(), 1);
    assert!(flag(&s, k, Acropolisut_01::TalkedToHairSalon));
    // the second talk gives nothing more
    a.activate(&s, SALON).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(colors(), 1);
    s.stop().await;
}

#[tokio::test]
async fn paid_cut_shortens_the_hair() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bella").await;
    let k = a.key(&s);
    customer(&s, k, 0, 5000, true);
    a.activate(&s, SALON).await;
    a.select(1).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(look(&s, k), (14, 255, 2000));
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
    customer(&s, k, 2, 12000, true);
    a.activate(&s, SALON).await;
    a.select(1).await;
    a.select(2).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(look(&s, k), (4, 255, 2000));
    s.stop().await;
}

#[tokio::test]
async fn short_of_gold_keeps_the_hair() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dana").await;
    let k = a.key(&s);
    customer(&s, k, 2, 9999, true);
    a.activate(&s, SALON).await;
    a.select(1).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(look(&s, k), (2, 0, 9999));
    s.stop().await;
}

/// security: gold spent while the last menu is open buys no cut.
#[tokio::test]
async fn cut_needs_the_gold_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "eve").await;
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
    let Some(hair) = women_ticket() else { return };
    let mut a = enter(&s, "fay").await;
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
    let Some(hair) = women_ticket() else { return };
    let mut a = enter(&s, "gwen").await;
    let k = a.key(&s);
    customer(&s, k, 0, 0, true);
    give(&s, k, hair.item_id, 1);
    a.activate(&s, SALON).await;
    a.select(2).await;
    a.select(2).await;
    s.step(|w| {
        let it =
            w.pc(k).unwrap().inventory.get_item_by(hair.item_id, lumeris_db::item::SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
    a.select(2).await;
    assert_eq!(look(&s, k), (0, 0, 0));
    s.stop().await;
}

#[tokio::test]
async fn men_are_turned_away() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "henry").await;
    let k = a.key(&s);
    customer(&s, k, 0, 0, false);
    s.step(|w| w.pc_mut(k).unwrap().gender = PcGender::Male);
    has(&a.activate(&s, SALON).await, 0x05DD);
    assert!(!flag(&s, k, Acropolisut_01::TalkedToHairSalon));
    s.stop().await;
}

#[tokio::test]
async fn request_board_marks_the_notice_read() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ivy").await;
    let k = a.key(&s);
    let read = || s.step(|w| w.pc(k).unwrap().a_mask.test_flag(Sinker::ReadNoticeBoard));
    // a low-level wizard only hears that nothing is posted
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = PcJob::WIZARD;
        pc.set_level(30);
    });
    has(&a.activate(&s, BOARD).await, 0x05DD);
    assert!(!read());
    s.step(|w| w.pc_mut(k).unwrap().set_level(40));
    a.activate(&s, BOARD).await;
    has(&a.select(1).await, 0x05DD);
    assert!(read());
    s.stop().await;
}
