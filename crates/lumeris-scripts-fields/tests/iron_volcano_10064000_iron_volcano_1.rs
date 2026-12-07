//! Mio's fourth assassin trial question on the real server: the medicine is given once, also after a full bag, and
//! a traded or sold one is not replaced. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::Job2X_03;
use lumeris_scripts_fields::iron_volcano_10064000_iron_volcano_1::{EVENTS, MIO};
use support::*;

const MEDICINE: u32 = 10000352;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn on_question_4(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        for f in [Job2X_03::Question1Correct, Job2X_03::Question2Correct, Job2X_03::Question3Correct] {
            pc.c_mask.set_flag(f, true);
        }
    });
}

/// Removes one medicine, as a trade or a shop sale would.
fn trade_away(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        let slot = p.inventory.get_item_by(MEDICINE, SearchType::ItemId).unwrap().slot;
        p.inventory.delete_item(slot, 1, &lumeris_db::gd().items.items);
    });
}

#[test]
fn registry_holds_mio() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert!(r.get(MIO.id).is_some_and(|d| d.name == MIO.name));
}

#[tokio::test]
async fn right_answer_gives_the_medicine_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    on_question_4(&s, k);
    a.activate(&s, MIO.id).await;
    a.select(3).await;
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    assert!(flag(&s, k, Job2X_03::Question4Correct));
    trade_away(&s, k);
    a.activate(&s, MIO.id).await;
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 0, "a traded medicine is not replaced");
    s.stop().await;
}

#[tokio::test]
async fn delayed_give_after_a_full_bag_also_closes_the_question() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    on_question_4(&s, k);
    // the bag was full on the right answer
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Job2X_03::MissedMedicine4, true));
    a.activate(&s, MIO.id).await;
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1, "the owed medicine is given");
    assert!(flag(&s, k, Job2X_03::Question4Correct));
    assert!(!flag(&s, k, Job2X_03::MissedMedicine4));
    trade_away(&s, k);
    a.activate(&s, MIO.id).await;
    // a client that answers the question again gets nothing: no question is open
    a.select(3).await;
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 0, "the question is not asked again");
    s.stop().await;
}
