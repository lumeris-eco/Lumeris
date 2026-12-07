//! Katy quest series, Anzu part on the real server: the jar trade, the Icy Prism, Teeto's crystal and Teeta.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::Neko_06;
use lumeris_scripts_quests::katy_quest_series_akaneko_2::EVENTS;
use support::*;

const BOTTLE: u32 = 11001340;
const KYOU_BODY: u32 = 11001342;
const TIDO: u32 = 11001343;
const WEIWEI: u32 = 11001344;
const BANDANA: u32 = 10017909;
const KYOU_PET: u32 = 10017908;
const ICY_PRISM: u32 = 10011002;
const CRYSTAL: u32 = 10011001;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// Starts the Anzu quest and sets the given steps.
fn anzu(s: &TestServer, k: ActorKey, steps: &[Neko_06]) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.a_mask.set_flag(Neko_06::AnzuQuestStarted, true);
        for &f in steps {
            pc.c_mask.set_flag(f, true);
        }
    });
}

fn drop_one(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11001233, "Script.M50019000.S11001233"),
        (11001229, "Script.M50019000.S11001229"),
        (BOTTLE, "Script.M50035000.S11001340"),
        (KYOU_BODY, "Script.M50036000.S11001342"),
        (11001341, "Script.M50036000.S11001341"),
        (TIDO, "Script.M50037000.S11001343"),
        (WEIWEI, "Script.M50037000.S11001344"),
        (10001029, "Script.M50038000.S10001029"),
        (11001347, "Script.M50039000.S11001347"),
        (11001348, "Script.M50039000.S11001348"),
        (11001706, "Script.M60902000.S11001706"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// The jar step sets its flag; back in the body the bandana becomes Kyou once and the quest steps clear.
#[tokio::test]
async fn bottle_turns_the_bandana_into_kyou_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "katy_bottle").await;
    let k = a.key(&s);
    anzu(&s, k, &[]);

    a.activate(&s, BOTTLE).await;
    a.select(1).await;
    assert!(flag(&s, k, Neko_06::CheckedBottle));

    // without the bandana the restored PC gets nothing
    anzu(&s, k, &[Neko_06::BodyRestored]);
    has(&a.activate(&s, BOTTLE).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, KYOU_PET)), 0);

    give(&s, k, BANDANA, 1);
    has(&a.activate(&s, BOTTLE).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, BANDANA)), 0);
    assert_eq!(s.step(|w| count(w, k, KYOU_PET)), 1);
    assert!(s.step(|w| w.pc(k).unwrap().a_mask.test_flag(Neko_06::GotAnzu)));
    assert!(!flag(&s, k, Neko_06::BodyRestored));
    assert!(!flag(&s, k, Neko_06::CheckedBottle));

    // a second bandana gives no second Kyou
    give(&s, k, BANDANA, 1);
    has(&a.activate(&s, BOTTLE).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, KYOU_PET)), 1);
    assert_eq!(s.step(|w| count(w, k, BANDANA)), 1);
    s.stop().await;
}

/// The Icy Prism restores the body and is spent.
#[tokio::test]
async fn icy_prism_restores_the_body() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "katy_prism").await;
    let k = a.key(&s);
    anzu(&s, k, &[Neko_06::LearnedRecoveryMethod]);
    give(&s, k, ICY_PRISM, 1);

    a.activate(&s, KYOU_BODY).await;
    has(&a.select(1).await, 0x05DD);
    assert!(flag(&s, k, Neko_06::BodyRestored));
    assert_eq!(s.step(|w| count(w, k, ICY_PRISM)), 0);
    s.stop().await;
}

/// security: a prism dropped while the menu is open restores nothing.
#[tokio::test]
async fn icy_prism_dropped_during_the_menu_restores_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "katy_prism_drop").await;
    let k = a.key(&s);
    anzu(&s, k, &[Neko_06::LearnedRecoveryMethod]);
    give(&s, k, ICY_PRISM, 1);

    a.activate(&s, KYOU_BODY).await;
    drop_one(&s, k, ICY_PRISM);
    a.select(1).await;
    assert!(!flag(&s, k, Neko_06::BodyRestored));
    s.stop().await;
}

/// Teeto gives his crystal once; Teeta then offers the same transport.
#[tokio::test]
async fn teeto_gives_the_crystal_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "katy_teeto").await;
    let k = a.key(&s);
    anzu(&s, k, &[Neko_06::AskedTaniaRep]);

    a.activate(&s, TIDO).await;
    assert_eq!(s.step(|w| count(w, k, CRYSTAL)), 1);
    assert!(flag(&s, k, Neko_06::TalkedToTito));
    has(&a.select(2).await, 0x05DD);

    a.activate(&s, TIDO).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, CRYSTAL)), 1);

    a.activate(&s, WEIWEI).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, CRYSTAL)), 1);
    assert!(!flag(&s, k, Neko_06::SearchAis));
    s.stop().await;
}
