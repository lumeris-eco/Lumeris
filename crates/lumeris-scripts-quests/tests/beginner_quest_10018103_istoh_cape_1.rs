//! Emir's East Cape tutorial, the garden rope and the Beginner Guide: their item, flag and gift paths on the real
//! server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Beginner01, Beginner02};
use lumeris_scripts_quests::beginner_quest_10018103_istoh_cape_1::EVENTS;
use support::*;

const EMIR: u32 = 18000179;
const ROPE: u32 = 18000180;
const GUIDE: u32 = 11000976;
const APPLE: u32 = 10002800;
const ZERICO: u32 = 10032810;
const SALAMANDER: u32 = 10013852;
const MEDAL: u32 = 10043081;
const LETTER: u32 = 10043190;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[30201003]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(EMIR).unwrap().name, "Script.M10018104.S18000179");
    assert_eq!(r.get(18000186).unwrap().name, "Script.路标.S18000186");
    assert_eq!(EVENTS.len(), 11);
}

/// security: the skip route gives its parting gifts once; the next talk only says goodbye.
#[tokio::test]
async fn skipping_the_tutorial_gives_the_gifts_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    a.activate(&s, EMIR).await;
    has(&a.select(1).await, 0x05F6);
    a.select(2).await;
    wait_until(&s, 2000, |w| count(w, k, MEDAL) == 1).await;
    assert!(flag(&s, k, Beginner01::GotEmilBadge));
    assert_eq!(s.step(|w| (count(w, k, 10009550), count(w, k, 50053600))), (1, 1));
    a.activate(&s, EMIR).await;
    assert_eq!(s.step(|w| (count(w, k, MEDAL), count(w, k, 10009550), count(w, k, 50053600))), (1, 1, 1));
    s.stop().await;
}

/// The apple, heavy-stone and salamander steps, each given once and only after the previous item is gone.
#[tokio::test]
async fn tutorial_steps_hand_out_one_item_each() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    a.activate(&s, EMIR).await;
    a.select(2).await;
    has(&a.select(6).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, APPLE)), 1);
    assert!(flag(&s, k, Beginner01::EmilApple));
    // the apple is still held: only the reminder
    has(&a.activate(&s, EMIR).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ZERICO)), 0);
    drop_all(&s, k, APPLE);
    a.activate(&s, EMIR).await;
    assert_eq!(s.step(|w| count(w, k, ZERICO)), 1);
    assert!(flag(&s, k, Beginner01::EmilHeavyItem));
    // the stone is still held: no salamander, and talking again gives no second stone
    a.activate(&s, EMIR).await;
    assert_eq!(s.step(|w| (count(w, k, ZERICO), count(w, k, SALAMANDER))), (1, 0));
    drop_all(&s, k, ZERICO);
    a.activate(&s, EMIR).await;
    assert_eq!(s.step(|w| count(w, k, SALAMANDER)), 1);
    assert!(flag(&s, k, Beginner01::EmilPuppet));
    // without a possessed marionette the step does not advance
    a.activate(&s, EMIR).await;
    assert!(!flag(&s, k, Beginner01::EmilKnife));
    assert_eq!(s.step(|w| count(w, k, SALAMANDER)), 1);
    s.stop().await;
}

/// The rope refuses before Emir's gifts, then takes the lent salamander back and climbs.
#[tokio::test]
async fn rope_takes_back_the_salamander() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    give(&s, k, SALAMANDER, 1);
    a.activate(&s, ROPE).await;
    assert_eq!(s.step(|w| count(w, k, SALAMANDER)), 1, "no badge: nothing taken");
    set(&s, k, Beginner01::GotEmilBadge);
    a.activate(&s, ROPE).await;
    wait_until(&s, 2000, |w| count(w, k, SALAMANDER) == 0).await;
    s.stop().await;
}

/// The guide takes the letter and sets the flag; without the letter nothing changes.
#[tokio::test]
async fn guide_takes_the_letter_of_thanks() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set(&s, k, Beginner02::ThankYouLetterStarted);
    a.activate(&s, GUIDE).await;
    assert!(!flag(&s, k, Beginner02::LetterGivenToGuide), "no letter: no progress");
    give(&s, k, LETTER, 1);
    has(&a.activate(&s, GUIDE).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, LETTER)), 0);
    assert!(flag(&s, k, Beginner02::LetterGivenToGuide));
    // the letter is handed over once
    give(&s, k, LETTER, 1);
    a.activate(&s, GUIDE).await;
    assert_eq!(s.step(|w| count(w, k, LETTER)), 1);
    s.stop().await;
}
