//! Teeta's prologue gift, Fraise's supplies turn-in and dual job switch, the Junior Warrior counter and the DEM
//! tutorial on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::DemForm;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::types::ContainerType;
use lumeris_scripts::flags::{Beginner01, DEMNewbie, DJQuest};
use lumeris_scripts_quests::beginner_quest_50032000_ruins_somewhere_1::EVENTS;
use support::*;

const TEETA: u32 = 13000165;
const TEETA_DEM: u32 = 11002162;
const DEM_CORE: u32 = 50080000;
const NS4410_CORE: u32 = 11002163;
const NS4410_TRAINING: u32 = 11002164;
const NS4410_CANYON: u32 = 11002165;
const NS4410_RADIO: u32 = 11002166;
const RECALL: u32 = 18001049;
const AMBUSH: u32 = 11002199;
const CANYON_EXIT: u32 = 10001790;
const QUARK: u32 = 11002174;
/// The DEM tutorial maps, the beginner instance exit (Uptown 10023100) and the DEM Customize Room.
const MAPS: &[u32] = &[DEM_CORE, 50081000, 50082000, 50083000, 50084000, 50085000, 10023100, 50072000];
const FRAISE_UPTOWN: u32 = 11004412;
const FRAISE_CORRIDOR: u32 = 11004402;
const WARRIOR: u32 = 11003467;
const GIFT: u32 = 10066307;
const TABLET: u32 = 10056902;
const CYLINDER: u32 = 10134400;
const LUNAR: u32 = 10135000;

async fn start() -> Option<TestServer> {
    // one map list for every test: only the first server of the binary installs it
    support::start(&[EVENTS], MAPS).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn cint(s: &TestServer, k: ActorKey, key: &str) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[key])
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(TEETA).unwrap().name, "Script.M50032000.S13000165");
    assert_eq!(r.get(FRAISE_UPTOWN).unwrap().name, "Script.DualJobQuest.S11004412");
    assert_eq!(r.get(WARRIOR).unwrap().name, "Script.M20070050.S11003467");
    assert_eq!(r.get(WARRIOR).unwrap().texts.quest_completed, "Well done. You have my respect.$R;");
    assert_eq!(EVENTS.len(), 18);
    assert_eq!(r.get(NS4410_RADIO).unwrap().name, "Script.M50083000.S11002166");
    assert_eq!(r.get(RECALL).unwrap().name, "Script.M50083000.S18001049");
}

/// security: a second talk gives no second gift and no more quest points.
#[tokio::test]
async fn prologue_gift_is_given_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, Beginner01::LeftAcropolis);
    let qp = s.step(|w| w.pc(k).unwrap().quest_remaining());
    has(&a.activate(&s, TEETA).await, 0x05F6);
    a.select(1).await;
    assert_eq!(s.step(|w| count(w, k, GIFT)), 1);
    assert_eq!(cint(&s, k, "NewQuestHack"), 1);
    assert_eq!(s.step(|w| w.pc(k).unwrap().quest_remaining()), qp);
    has(&a.activate(&s, TEETA).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, GIFT)), 1);
    s.stop().await;
}

/// The supplies are taken together and unlock Uptown.
#[tokio::test]
async fn supplies_turn_in_unlocks_uptown() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, DJQuest::Learned);
    for id in [TABLET, CYLINDER, LUNAR] {
        give(&s, k, id, 4);
    }
    has(&a.activate(&s, FRAISE_CORRIDOR).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, TABLET), count(w, k, CYLINDER), count(w, k, LUNAR))), (1, 1, 1));
    assert!(flag(&s, k, DJQuest::FraiseItemsGiven));
    assert!(flag(&s, k, DJQuest::UptownUnlocked));
    s.stop().await;
}

/// Abuse: one short supply takes nothing and sets no flag.
#[tokio::test]
async fn short_supplies_take_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, DJQuest::Learned);
    give(&s, k, TABLET, 3);
    give(&s, k, CYLINDER, 3);
    give(&s, k, LUNAR, 2);
    a.activate(&s, FRAISE_CORRIDOR).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, TABLET), count(w, k, CYLINDER), count(w, k, LUNAR))), (3, 3, 2));
    assert!(!flag(&s, k, DJQuest::FraiseItemsGiven));
    assert!(!flag(&s, k, DJQuest::UptownUnlocked));
    s.stop().await;
}

/// security: choosing a new dual job resets the switch chain before the window opens.
#[tokio::test]
async fn dual_job_switch_resets_the_chain_first() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set(&s, k, DJQuest::UptownUnlocked);
    set(&s, k, DJQuest::SwitchStarted);
    set(&s, k, DJQuest::SwitchBossDone);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.dual_job_id = 1;
        pc.c_int["DJ_abyss_red"] = 9;
    });
    has(&a.activate(&s, FRAISE_UPTOWN).await, 0x05F6);
    has(&a.select(2).await, 0x05F6);
    a.select(1).await;
    wait_until(&s, 2000, |w| !w.pc(k).unwrap().c_mask.test_flag(DJQuest::SwitchBossDone)).await;
    assert!(!flag(&s, k, DJQuest::SwitchStarted));
    assert_eq!(cint(&s, k, "DJ_abyss_red"), 0);
    s.stop().await;
}

/// Without a dual job the switch is refused and no flag changes.
#[tokio::test]
async fn dual_job_switch_needs_a_dual_job() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set(&s, k, DJQuest::UptownUnlocked);
    a.activate(&s, FRAISE_UPTOWN).await;
    has(&a.select(2).await, 0x05DD);
    assert!(!flag(&s, k, DJQuest::SwitchStarted));
    s.stop().await;
}

/// The Junior Warrior's "Nothing" ends the event.
#[tokio::test]
async fn junior_warrior_nothing_ends() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    has(&a.activate(&s, WARRIOR).await, 0x05F6);
    has(&a.select(3).await, 0x05DD);
    s.stop().await;
}

/// A new DEM wakes from Teeta's dream into its own DEM tutorial instance, not on Amis' airship.
#[tokio::test]
async fn dem_dream_opens_the_dem_tutorial() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "demdream").await;
    let k = a.key(&s);
    a.activate(&s, TEETA_DEM).await;
    // copying the tutorial map is slow while the other tests start their servers
    wait_until(&s, 30000, |w| w.pc(k).unwrap().c_int["Beginner_Map"] != 0).await;
    let inst = cint(&s, k, "Beginner_Map") as u32;
    assert!(inst > DEM_CORE && inst < DEM_CORE + 1000, "instance {inst}");
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == inst).await;
    s.stop().await;
}

/// The PC's beginner instance once it is an instance of `template` and the PC stands on it.
async fn wait_instance(s: &TestServer, k: ActorKey, template: u32) -> u32 {
    // copying a tutorial map is slow while the other tests start their servers
    wait_until(s, 30000, |w| {
        let inst = w.pc(k).unwrap().c_int["Beginner_Map"] as u32;
        inst > template && inst < template + 1000 && w.pc(k).unwrap().map_id == inst
    })
    .await;
    cint(s, k, "Beginner_Map") as u32
}

fn ep(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().ep)
}

/// City Core: the form change lesson, the Blade Hand once in Machina Form, 6 EP once the arm part is fitted, then
/// the Training Room.
#[tokio::test]
async fn dem_core_gives_the_blade_hand_and_six_ep() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "demcore").await;
    let k = a.key(&s);
    // no "hear it again" menu: the lesson goes straight on
    let got = a.activate(&s, NS4410_CORE).await;
    assert!(!ops(&got).contains(&0x05F6), "{:04X?}", ops(&got));
    assert!(flag(&s, k, DEMNewbie::HeardFormChangeIntro));
    // Normal Form: only the reminder
    a.activate(&s, NS4410_CORE).await;
    assert_eq!(s.step(|w| count(w, k, 81500300)), 0);
    s.step(|w| w.pc_mut(k).unwrap().form = DemForm::Machina);
    a.activate(&s, NS4410_CORE).await;
    assert_eq!(s.step(|w| count(w, k, 81500300)), 1);
    // no arm part fitted: no EP, no second Blade Hand
    let ep0 = ep(&s, k);
    a.activate(&s, NS4410_CORE).await;
    assert_eq!(ep(&s, k), ep0);
    assert_eq!(s.step(|w| count(w, k, 81500300)), 1);
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let it = items.new_item(81500300, true);
        w.pc_mut(k).unwrap().inventory.add_item(ContainerType::RightHand2, it, items).unwrap();
    });
    a.activate(&s, NS4410_CORE).await;
    assert_eq!(ep(&s, k), ep0 + 6);
    assert!(flag(&s, k, DEMNewbie::GotEp));
    wait_instance(&s, k, 50081000).await;
    s.stop().await;
}

/// Training Room: 30 EP, the Melee Chip BOX with DEMIC Customize, Cost Limit Add alpha and beta, each once; Step
/// Canyon only with alpha active.
#[tokio::test]
async fn dem_training_gives_ep_chips_and_cost_limit_items() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "demtrain").await;
    let k = a.key(&s);
    let ep0 = ep(&s, k);
    a.activate(&s, NS4410_TRAINING).await;
    assert_eq!(ep(&s, k), ep0 + 30);
    assert_eq!(s.step(|w| (count(w, k, 20050536), count(w, k, 16006432))), (1, 1));
    // the DEMIC lesson gives nothing
    a.activate(&s, NS4410_TRAINING).await;
    assert_eq!(s.step(|w| (count(w, k, 20050536), count(w, k, 16006432))), (1, 1));
    a.activate(&s, NS4410_TRAINING).await;
    assert_eq!(s.step(|w| (count(w, k, 16006102), count(w, k, 16006112))), (1, 1));
    // alpha not used yet: no warp, nothing more
    a.activate(&s, NS4410_TRAINING).await;
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 4);
    assert_eq!(s.step(|w| (count(w, k, 16006102), count(w, k, 16006112))), (1, 1));
    assert_eq!(ep(&s, k), ep0 + 30);
    s.step(|w| w.pc_mut(k).unwrap().c_str["CostLimitAlphaExpiry"] = "2999-01-01 00:00:00".into());
    // a chip still in the bag: the first "ready" talk only reminds, once
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let it = items.new_item(85100000, true);
        w.pc_mut(k).unwrap().inventory.add_item(ContainerType::Body, it, items).unwrap();
    });
    a.activate(&s, NS4410_TRAINING).await;
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 4);
    assert_eq!(cint(&s, k, "DEM_Reminded"), 1);
    a.activate(&s, NS4410_TRAINING).await;
    wait_instance(&s, k, 50082000).await;
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 5);
    s.stop().await;
}

/// Step Canyon ambush: no menu at the kill order; the scene runs on and opens the escape canyon.
#[tokio::test]
async fn dem_canyon_ambush_has_no_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "demambush").await;
    let k = a.key(&s);
    // any own beginner instance stands in for the canyon
    a.activate(&s, TEETA_DEM).await;
    wait_instance(&s, k, DEM_CORE).await;
    s.step(|w| w.pc_mut(k).unwrap().c_int["DEM_Tutorial"] = 5);
    let mut got = a.activate(&s, AMBUSH).await;
    wait_instance(&s, k, 50083000).await;
    got.extend(a.c.drain_for(300).await);
    assert!(!ops(&got).contains(&0x05F6), "{:04X?}", ops(&got));
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 6);
    s.stop().await;
}

/// Step Canyon after the ambush: two radio calls, each from a click on DEM-NS4410 in the escape canyon, bring the PC
/// back to DEM-NS4410, who hands the Gun Hand and the Axe Hand with their chip boxes once each; the exit stays shut
/// until the third run, which reaches Hell Desert.
#[tokio::test]
async fn dem_canyon_escape_hands_gun_and_axe_then_hell_desert() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "demcanyon").await;
    let k = a.key(&s);
    // any own beginner instance stands in for the canyon after the ambush
    a.activate(&s, TEETA_DEM).await;
    wait_instance(&s, k, DEM_CORE).await;
    s.step(|w| w.pc_mut(k).unwrap().c_int["DEM_Tutorial"] = 6);
    // the exit does not call: only the radio click does
    a.activate(&s, CANYON_EXIT).await;
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 6);
    assert!(s.step(|w| w.pc(k).unwrap().map_id) < 50082000);
    // the recall area near the canyon's far end makes the first call
    a.activate(&s, RECALL).await;
    wait_instance(&s, k, 50082000).await;
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 7);
    a.activate(&s, NS4410_CANYON).await;
    assert_eq!(s.step(|w| (count(w, k, 81700000), count(w, k, 20050537))), (1, 1));
    // the first talk again only repeats the gear pages
    a.activate(&s, NS4410_CANYON).await;
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 8);
    a.activate(&s, NS4410_CANYON).await;
    wait_instance(&s, k, 50083000).await;
    assert_eq!(s.step(|w| count(w, k, 81700000)), 1);
    a.activate(&s, CANYON_EXIT).await;
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 9);
    a.activate(&s, NS4410_RADIO).await;
    wait_instance(&s, k, 50082000).await;
    a.activate(&s, NS4410_CANYON).await;
    assert_eq!(s.step(|w| (count(w, k, 81400000), count(w, k, 20050538))), (1, 1));
    a.activate(&s, NS4410_CANYON).await;
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 11);
    a.activate(&s, NS4410_CANYON).await;
    wait_instance(&s, k, 50083000).await;
    // after the last escape the radio is silent
    a.activate(&s, NS4410_RADIO).await;
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 12);
    a.activate(&s, CANYON_EXIT).await;
    wait_until(&s, 5000, |w| w.pc(k).unwrap().map_id == 50084000).await;
    assert_eq!(cint(&s, k, "Beginner_Map"), 0);
    assert_eq!(s.step(|w| (count(w, k, 81700000), count(w, k, 81400000))), (1, 1));
    s.stop().await;
}

/// Dr. Quark: the DEManual and the four beginner support items, 30 more EP, then the DEM Customize Room.
#[tokio::test]
async fn dem_quark_gives_the_starter_items_and_thirty_ep() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "demquark").await;
    let k = a.key(&s);
    a.activate(&s, TEETA_DEM).await;
    wait_instance(&s, k, DEM_CORE).await;
    // before the canyon is done Quark gives nothing
    a.activate(&s, QUARK).await;
    a.select(2).await;
    a.select(1).await;
    a.select(1).await;
    wait_until(&s, 5000, |w| w.pc(k).unwrap().map_id == 50072000).await;
    assert_eq!(s.step(|w| count(w, k, 10063701)), 0);
    // and does not start DEM tutorial 2
    assert_eq!(cint(&s, k, "DEM_Tutorial2"), 0);
    a.activate(&s, TEETA_DEM).await;
    wait_until(&s, 5000, |w| w.pc(k).unwrap().map_id != 50072000).await;
    wait_instance(&s, k, DEM_CORE).await;
    s.step(|w| w.pc_mut(k).unwrap().c_int["DEM_Tutorial"] = 12);
    let ep0 = ep(&s, k);
    a.activate(&s, QUARK).await;
    // the three 2013 menus: "Primula? / Got it", "How do I get back here?", "Got it"
    a.select(2).await;
    a.select(1).await;
    a.select(1).await;
    wait_until(&s, 5000, |w| w.pc(k).unwrap().map_id == 50072000).await;
    for id in [10063701, 16000203, 16000105, 16001008, 16001107] {
        assert_eq!(s.step(|w| count(w, k, id)), 1, "item {id}");
    }
    assert_eq!(ep(&s, k), ep0 + 30);
    assert_eq!(cint(&s, k, "DEM_QuarkEp"), 2);
    assert_eq!(cint(&s, k, "Beginner_Map"), 0);
    assert_eq!(cint(&s, k, "DEM_Tutorial"), 13);
    // DEM tutorial 2 starts
    assert_eq!(cint(&s, k, "DEM_Tutorial2"), 1);
    s.stop().await;
}
