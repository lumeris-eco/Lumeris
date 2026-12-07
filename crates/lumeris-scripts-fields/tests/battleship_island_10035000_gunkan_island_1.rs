//! Battleship Island: the Thief Guild Member, the Veteran Merchant and the Wind Spirit on the real server (item, flag
//! and trade paths).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Degura, JJDFlags, Job2X_03, NDFlags};
use lumeris_scripts_fields::battleship_island_10035000_gunkan_island_1::EVENTS;
use support::*;

const THIEF: u32 = 11000519;
const MERCHANT: u32 = 11000800;
const WIND_SPIRIT: u32 = 11000110;

const MEDICINE: u32 = 10000309;
const BLUE_EGG: u32 = 10050851;
const RED_EGG: u32 = 10050852;
const FIERY_DRAGON: u32 = 10052301;
const TOPAZ: u32 = 60091051;
const HUNTER_BOW: u32 = 10012000;
const WIND_BOW: u32 = 60091055;
const WIND_STONE: u32 = 10011207;
const WOODEN_ARROW: u32 = 10026400;
const WIND_ARROW: u32 = 10026507;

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
        (THIEF, "Script.M10035000.S11000519"),
        (MERCHANT, "Script.M10035000.S11000800"),
        (WIND_SPIRIT, "Script.M10035000.S11000110"),
        (11001259, "Script.M10059100.S11001259"),
        (11002463, "Script.M10099000.S11002463"),
        (11001350, "Script.M20003000.S11001350"),
        (11000103, "Script.M20003000.S11000103"),
        (11001351, "Script.M20003000.S11001351"),
        (12002029, "Script.M20004000.S12002029"),
        (11000547, "Script.M10061000.S11000547"),
        (11000548, "Script.M10061000.S11000548"),
        (12002054, "Script.M10061000.S12002054"),
        (11000549, "Script.M10061000.S11000549"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn thief_gives_the_exam_medicine_only_while_none_is_held() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "thief").await;
    let k = a.key(&s);
    set(&s, k, Job2X_03::JobChangeStarted);
    a.activate(&s, THIEF).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    assert!(flag(&s, k, Job2X_03::Question1Correct));
    // a second talk while the medicine is held gives only the hint
    has(&a.activate(&s, THIEF).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    s.stop().await;
}

#[tokio::test]
async fn thief_does_not_replace_a_traded_away_medicine() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "farmer").await;
    let k = a.key(&s);
    set(&s, k, Job2X_03::JobChangeStarted);
    a.activate(&s, THIEF).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    // the medicine leaves the bag (traded, dropped or sold), then the NPC is asked again
    drop_all(&s, k, MEDICINE);
    has(&a.activate(&s, THIEF).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 0);
    // a wrong second answer does not hand out another copy either, it only resets the question
    set(&s, k, Job2X_03::Question2Wrong);
    has(&a.activate(&s, THIEF).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 0);
    assert!(!flag(&s, k, Job2X_03::Question2Wrong));
    assert!(flag(&s, k, Job2X_03::Question1Correct));
    s.stop().await;
}

#[tokio::test]
async fn thief_gives_the_owed_medicine_after_a_full_bag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "owed").await;
    let k = a.key(&s);
    set(&s, k, Job2X_03::MissedMedicine1);
    has(&a.activate(&s, THIEF).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    assert!(flag(&s, k, Job2X_03::Question1Correct) && !flag(&s, k, Job2X_03::MissedMedicine1));
    s.stop().await;
}

#[tokio::test]
async fn merchant_hatches_the_red_egg() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "hatcher").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_value("ND", NDFlags::DesperateMerchantDone as i32, true));
    give(&s, k, RED_EGG, 1);
    a.activate(&s, MERCHANT).await;
    assert!(flag(&s, k, Degura::FirstTalk) && flag(&s, k, Degura::HasCrimsonDraguEgg));
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, RED_EGG), count(w, k, FIERY_DRAGON))), (0, 1));
    s.stop().await;
}

#[tokio::test]
async fn merchant_gives_no_dragon_when_the_egg_is_dropped_during_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dropper").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_value("ND", NDFlags::DesperateMerchantDone as i32, true));
    give(&s, k, RED_EGG, 1);
    give(&s, k, BLUE_EGG, 1);
    a.activate(&s, MERCHANT).await;
    a.select(1).await;
    a.select(1).await;
    drop_all(&s, k, RED_EGG);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, FIERY_DRAGON), count(w, k, BLUE_EGG))), (0, 1));
    s.stop().await;
}

#[tokio::test]
async fn wind_spirit_trades_the_topaz_and_bow_for_the_wind_bow() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "archer").await;
    let k = a.key(&s);
    give(&s, k, TOPAZ, 1);
    give(&s, k, HUNTER_BOW, 1);
    a.activate(&s, WIND_SPIRIT).await;
    assert!(s.step(|w| w.pc(k).unwrap().c_mask.test("JJD", JJDFlags::WindSpiritFirstTalk as i32)));
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, TOPAZ), count(w, k, HUNTER_BOW), count(w, k, WIND_BOW))), (0, 0, 1));
    s.stop().await;
}

#[tokio::test]
async fn wind_spirit_converts_arrows_and_refuses_without_the_stone() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fletcher").await;
    let k = a.key(&s);
    give(&s, k, WIND_STONE, 1);
    give(&s, k, WOODEN_ARROW, 5);
    a.activate(&s, WIND_SPIRIT).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, WIND_STONE), count(w, k, WOODEN_ARROW), count(w, k, WIND_ARROW))), (0, 0, 5));

    // abuse: the stone is dropped while the menu is open
    give(&s, k, WIND_STONE, 1);
    give(&s, k, WOODEN_ARROW, 5);
    a.activate(&s, WIND_SPIRIT).await;
    drop_all(&s, k, WIND_STONE);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, WOODEN_ARROW), count(w, k, WIND_ARROW))), (5, 5));
    s.stop().await;
}
