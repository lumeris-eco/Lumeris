//! Snopp Snowfield and Sky Open Cafe: the Water Spirit and the Male Hairstyle NPC on the real server (item, flag and
//! trade paths).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Crystal, Job2X_06, RLSXYFlags};
use lumeris_scripts_fields::relus_snowfield_10002000_snopp_snowfield_1::EVENTS;
use support::*;

const WATER_SPIRIT: u32 = 11000112;
const HAIRSTYLE: u32 = 11001338;

const CRYSTAL: u32 = 10014300;
const AQUAMARINE: u32 = 60091051;
const HUNTER_BOW: u32 = 10012200;
const WATER_BOW: u32 = 60091053;
const WATER_STONE: u32 = 10011203;
const WOODEN_ARROW: u32 = 10026400;
const WATER_ARROW: u32 = 10026504;
const MIDSUMMER: u32 = 10020788;
const LOVELY: u32 = 10020768;
const BOX_15: u32 = 10022115;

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

fn hair(s: &TestServer, k: ActorKey) -> (u16, u16) {
    s.step(|w| {
        let pc = w.pc(k).unwrap();
        (pc.hair_style(), pc.wig())
    })
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (WATER_SPIRIT, "Script.M10002000.S11000112"),
        (11001337, "Script.M11001337.S11001337"),
        (11001448, "Script.M11001448.S11001448"),
        (HAIRSTYLE, "Script.S11001338"),
        (11001449, "Script.M11001448.S11001449"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn water_spirit_infuses_the_crystal_and_blesses_the_pilgrim() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "crystal").await;
    let k = a.key(&s);
    set(&s, k, Crystal::StartedCollecting);
    give(&s, k, CRYSTAL, 1);
    has(&a.activate(&s, WATER_SPIRIT).await, 0x05DD);
    assert!(flag(&s, k, Crystal::MetWaterSpirit));
    assert!(!flag(&s, k, RLSXYFlags::TalkedToWaterSpirit));

    set(&s, k, Job2X_06::JobChangeStarted);
    has(&a.activate(&s, WATER_SPIRIT).await, 0x05DD);
    assert!(flag(&s, k, RLSXYFlags::TalkedToWaterSpirit));
    assert!(flag(&s, k, Job2X_06::PrayedWaterSpirit));
    s.stop().await;
}

#[tokio::test]
async fn water_spirit_trades_the_aquamarine_and_bow_for_the_water_bow() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bowman").await;
    let k = a.key(&s);
    give(&s, k, AQUAMARINE, 1);
    give(&s, k, HUNTER_BOW, 1);
    a.activate(&s, WATER_SPIRIT).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, AQUAMARINE), count(w, k, HUNTER_BOW), count(w, k, WATER_BOW))), (0, 0, 1));

    // abuse: the gem is dropped while the menu is open
    give(&s, k, AQUAMARINE, 1);
    give(&s, k, HUNTER_BOW, 1);
    a.activate(&s, WATER_SPIRIT).await;
    drop_all(&s, k, AQUAMARINE);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, HUNTER_BOW), count(w, k, WATER_BOW))), (1, 1));
    s.stop().await;
}

#[tokio::test]
async fn water_spirit_converts_arrows_up_to_two_hundred() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "arrows").await;
    let k = a.key(&s);
    give(&s, k, WATER_STONE, 1);
    give(&s, k, WOODEN_ARROW, 7);
    a.activate(&s, WATER_SPIRIT).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, WATER_STONE), count(w, k, WOODEN_ARROW), count(w, k, WATER_ARROW))), (0, 0, 7));

    give(&s, k, WATER_STONE, 1);
    give(&s, k, WOODEN_ARROW, 250);
    a.activate(&s, WATER_SPIRIT).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, WOODEN_ARROW), count(w, k, WATER_ARROW))), (50, 207));

    // abuse: the stone is dropped while the menu is open
    give(&s, k, WATER_STONE, 1);
    a.activate(&s, WATER_SPIRIT).await;
    drop_all(&s, k, WATER_STONE);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, WOODEN_ARROW), count(w, k, WATER_ARROW))), (50, 207));
    s.stop().await;
}

#[tokio::test]
async fn hairstyle_takes_the_letter_it_checks() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "barber").await;
    let k = a.key(&s);
    give(&s, k, LOVELY, 1);
    a.activate(&s, HAIRSTYLE).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(hair(&s, k), (17, 255));
    assert_eq!(s.step(|w| count(w, k, LOVELY)), 0);

    // the Midsummer letter pays for its own style
    give(&s, k, MIDSUMMER, 1);
    a.activate(&s, HAIRSTYLE).await;
    a.select(1).await;
    has(&a.select(11).await, 0x05DD);
    assert_eq!(hair(&s, k), (25, 255));
    assert_eq!(s.step(|w| count(w, k, MIDSUMMER)), 0);

    // abuse: the letter is dropped while the letter menu is open
    give(&s, k, LOVELY, 1);
    a.activate(&s, HAIRSTYLE).await;
    a.select(1).await;
    drop_all(&s, k, LOVELY);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(hair(&s, k), (25, 255));
    s.stop().await;
}

#[tokio::test]
async fn hairstyle_opens_treasure_box_15_only_with_the_box() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "boxer").await;
    let k = a.key(&s);
    let before = s.step(|w| held(w, k).len());
    has(&a.activate(&s, HAIRSTYLE).await, 0x05F6);
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| held(w, k).len()), before);

    give(&s, k, BOX_15, 1);
    a.activate(&s, HAIRSTYLE).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, BOX_15)), 0);
    s.stop().await;
}
