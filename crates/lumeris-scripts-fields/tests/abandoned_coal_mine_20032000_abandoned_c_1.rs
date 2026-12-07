//! East Acronia Coast and Plains: the Light Spirit, Miss Pamela, the Thief Guild Member and the Cafe Clerk on the
//! real server (item, flag and trade paths).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Crystal, DHAFlags, EmilLetter, Job2X_03};
use lumeris_scripts_fields::abandoned_coal_mine_20032000_abandoned_c_1::EVENTS;
use support::*;

const LIGHT_SPIRIT: u32 = 11000113;
const PAMELA: u32 = 11000346;
const THIEF: u32 = 11000517;
const CLERK: u32 = 11000435;

const LIGHT_STONE: u32 = 10011210;
const WOODEN_ARROW: u32 = 10026400;
const LIGHT_ARROW: u32 = 10026510;
const ROC_EGG: u32 = 10050800;
const MEDICINE: u32 = 10000350;
const EMIL_LETTER: u32 = 10043081;
const JAM: u32 = 10033900;
const CRYSTAL: u32 = 10014300;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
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
    for (id, name) in [
        (11000104, "Script.M20032000.S11000104"),
        (11000343, "Script.M10034000.S11000343"),
        (11000099, "Script.M10034000.S11000099"),
        (LIGHT_SPIRIT, "Script.M10034000.S11000113"),
        (11000915, "Script.M10034000.S11000915"),
        (PAMELA, "Script.M10034000.S11000346"),
        (11000910, "Script.M10034000.S11000910"),
        (11001200, "Script.M10034000.S11001200"),
        (THIEF, "Script.M10034000.S11000517"),
        (11001199, "Script.M10034000.S11001199"),
        (12001064, "Script.M10025000.S12001064"),
        (11001119, "Script.M10025000.S11001119"),
        (CLERK, "Script.M30010003.S11000435"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn light_spirit_turns_the_wooden_arrows_into_light_arrows() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, LIGHT_STONE, 2);
    give(&s, k, WOODEN_ARROW, 5);
    a.activate(&s, LIGHT_SPIRIT).await;
    assert!(flag(&s, k, DHAFlags::TalkedToLightSpirit));
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, LIGHT_STONE), count(w, k, WOODEN_ARROW), count(w, k, LIGHT_ARROW))), (1, 0, 5));
    s.stop().await;
}

/// The Light Spirit records its own crystal flag, not the wind spirit's.
#[tokio::test]
async fn light_spirit_sets_its_own_crystal_flag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mimas").await;
    let k = a.key(&s);
    set(&s, k, Crystal::StartedCollecting);
    give(&s, k, CRYSTAL, 1);
    a.activate(&s, LIGHT_SPIRIT).await;
    assert!(flag(&s, k, Crystal::MetLightSpirit));
    assert!(!flag(&s, k, Crystal::MetWindSpirit));
    s.stop().await;
}

/// security: a stone dropped while the menu is open converts nothing.
#[tokio::test]
async fn light_spirit_converts_nothing_without_the_stone() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    give(&s, k, LIGHT_STONE, 1);
    give(&s, k, WOODEN_ARROW, 5);
    a.activate(&s, LIGHT_SPIRIT).await;
    drop_all(&s, k, LIGHT_STONE);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, WOODEN_ARROW), count(w, k, LIGHT_ARROW))), (5, 0));
    s.stop().await;
}

async fn pamela_to_the_last_menu(s: &TestServer, a: &mut Player) -> ActorKey {
    let k = a.key(s);
    set(s, k, DHAFlags::TalkedToMissPamela);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::ARCHER);
    a.activate(s, PAMELA).await;
    a.select(1).await;
    a.select(2).await;
    a.select(2).await;
    a.select(1).await;
    k
}

#[tokio::test]
async fn pamela_gives_an_archer_one_roc_egg() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = pamela_to_the_last_menu(&s, &mut a).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ROC_EGG)), 1);
    assert!(flag(&s, k, DHAFlags::GotPet));
    s.stop().await;
}

/// security: a pet flag set while the last menu is open stops a second pet.
#[tokio::test]
async fn pamela_gives_no_second_pet() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = pamela_to_the_last_menu(&s, &mut a).await;
    set(&s, k, DHAFlags::GotPet);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ROC_EGG)), 0);
    s.stop().await;
}

#[tokio::test]
async fn thief_gives_the_medicine_once_for_the_right_answer() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set(&s, k, Job2X_03::Question1Correct);
    a.activate(&s, THIEF).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    assert!(flag(&s, k, Job2X_03::Question2Correct));
    // talking again while holding it gives nothing more
    has(&a.activate(&s, THIEF).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    s.stop().await;
}

#[tokio::test]
async fn thief_does_not_replace_a_traded_medicine() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set(&s, k, Job2X_03::Question1Correct);
    a.activate(&s, THIEF).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    // the medicine leaves the bag (traded, stored or sold); talking again gives no new one
    drop_all(&s, k, MEDICINE);
    has(&a.activate(&s, THIEF).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 0);
    assert!(flag(&s, k, Job2X_03::Question2Correct));
    // the same holds after a wrong answer at the next question
    set(&s, k, Job2X_03::Question3Wrong);
    has(&a.activate(&s, THIEF).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 0);
    assert!(!flag(&s, k, Job2X_03::Question3Wrong));
    s.stop().await;
}

#[tokio::test]
async fn cafe_clerk_trades_the_letter_for_jam() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    give(&s, k, EMIL_LETTER, 1);
    a.activate(&s, CLERK).await;
    assert_eq!(s.step(|w| (count(w, k, EMIL_LETTER), count(w, k, JAM))), (0, 1));
    has(&a.select(3).await, 0x05DD);
    assert!(!flag(&s, k, EmilLetter::QuestDone));
    s.stop().await;
}

/// security: without the letter the clerk only offers the quest counter and gives no jam.
#[tokio::test]
async fn cafe_clerk_gives_no_jam_without_the_letter() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    a.activate(&s, CLERK).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, JAM)), 0);
    s.stop().await;
}
