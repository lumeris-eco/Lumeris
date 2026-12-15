//! The shared NPC and item behaviours of `bases`, each run through one event built from it, on the real server.
//! Each test prints "skipped" without PostgreSQL or the game data.

mod support;

use lumeris_db::global::PcRace;
use lumeris_map_core::script::EventDef;
use lumeris_scripts::base_event;
use lumeris_scripts::bases::{self, SKILL_SCROLLS};
use lumeris_scripts::flags::World_01;
use support::*;

const ROKUHIME: u32 = 11000265;
const DEM_RESEARCHER: u32 = 18001118;
const WRP: u32 = 12001171;
const ECOIN: u32 = 11001733;
const DUNGEON_MASTER: u32 = 11004710;
const STR_BOX: u32 = 90002017;
const ZWEI_BOX: u32 = 90000607;
const PLUM_BOX: u32 = 90000238;
const FUN_BOX: u32 = 90002031;
const TICKET: u32 = 90002030;
const PARTY_SUMMON: u32 = 90000240;
const RING_SUMMON: u32 = 90000242;
const SUMMON_S: u32 = 90000140;

const STR_POOL: [u32; 68] = bases::stat_pool(85100000);
const ZWEI_NAMES: [&str; 3] = ["Consecutive Thrust", "Iai 3-Stage", "Dual Arrow"];
const ZWEI_CHIPS: [u32; 3] = [85402100, 85400200, 85403200];
const FUN_POOL: [u32; 2] = [10063060, 10063500];
const RIDE: [u32; 2] = [10090100, 10090900];
const HEART: [u32; 2] = [10123900, 10093700];
const SUMMON_POOL: [u32; 2] = [10820101, 10830003];

static SET: [EventDef; 13] = [
    bases::rokuhime(ROKUHIME, "Script.M10025000.S11000265"),
    bases::dem_researcher(DEM_RESEARCHER, "Script.DEMResearchers.S18001118"),
    bases::wrp_ranking(WRP, "Script.M12021000.S12001171"),
    bases::ecoin_counter(ECOIN, "Script.M31301000.S11001733"),
    bases::daily_dungeon_master(DUNGEON_MASTER, "Script.DailyDungeonMaster10"),
    base_event!(STR_BOX, "Script.ItemSpecific.S90002017_STRBox", Npc, bases::open_chip_box(16011000, &STR_POOL)),
    base_event!(ZWEI_BOX, "Script.ItemSpecific.S90000607", Npc, bases::dem_skill_box(16018100, "Choose a skill chip:", &ZWEI_NAMES, &ZWEI_CHIPS)),
    base_event!(PLUM_BOX, "Script.ItemSpecific.S90000238", Npc, bases::skill_card_box(16004401, 5)),
    base_event!(FUN_BOX, "Script.ItemSpecific.S90002031_FunPartnerBox", Npc, bases::random_partner(20050599, &FUN_POOL)),
    base_event!(TICKET, "Script.ItemSpecific.S90002030_PartnerExchangeTicket", Npc, bases::weighted_partner(16002802, &RIDE, &HEART, 20)),
    base_event!(PARTY_SUMMON, "Script.ItemSpecific.S90000240", Item, bases::summon_party(16004902, false)),
    base_event!(RING_SUMMON, "Script.ItemSpecific.S90000242", Item, bases::summon_ring(16004952, false)),
    base_event!(SUMMON_S, "Script.ItemSpecific.S90000140", Item, bases::summon_monster(29002100, &SUMMON_POOL)),
];

async fn start() -> Option<TestServer> {
    support::start(&[&SET], &[]).await
}

#[test]
fn pools_are_built_in_order() {
    assert_eq!(STR_POOL[..3], [85100000, 85100100, 85100200]);
    assert_eq!(STR_POOL[67], 85106700);
    assert_eq!(bases::combine::<4>(&RIDE, &HEART), [10090100, 10090900, 10123900, 10093700]);
}

#[tokio::test]
async fn rokuhime_explains_once_then_opens_the_quests() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    let got = a.activate(&s, ROKUHIME).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05DD);
    assert!(flag(&s, k, World_01::TalkedToRokuki));
    has(&a.activate(&s, ROKUHIME).await, 0x1964);
    s.stop().await;
}

#[tokio::test]
async fn dem_researcher_serves_only_dem() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    let got = a.activate(&s, DEM_RESEARCHER).await;
    assert!(!ops(&got).contains(&0x05F6), "no menu for a non-DEM: {:04X?}", ops(&got));
    assert_eq!(*ops(&got).last().unwrap(), 0x05DD);
    s.step(|w| w.pc_mut(k).unwrap().race = PcRace::Dem);
    has(&a.activate(&s, DEM_RESEARCHER).await, 0x05F6);
    has(&a.select(3).await, 0x05DD);
    s.stop().await;
}

#[tokio::test]
async fn wrp_ranking_opens_the_ranking_window() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let got = a.activate(&s, WRP).await;
    assert!(got.contains(&hex("06 06 00000001 00000017 FFFFFFFF FFFFFFFF 00")), "{:04X?}", ops(&got));
    s.stop().await;
}

#[tokio::test]
async fn ecoin_counter_sells_ecoin_for_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(1000));
    a.activate(&s, ECOIN).await;
    has(&a.select(2).await, 0x05F4);
    has(&a.reply(&input("5")).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (w.pc(k).unwrap().gold(), w.pc(k).unwrap().ecoin())), (500, 5));
    // security: 42949673 ecoin cost 4294967300 gold, which must not wrap to 4
    a.activate(&s, ECOIN).await;
    a.select(2).await;
    a.reply(&input("42949673")).await;
    a.select(1).await;
    assert_eq!(s.step(|w| (w.pc(k).unwrap().gold(), w.pc(k).unwrap().ecoin())), (500, 5));
    s.stop().await;
}

#[tokio::test]
async fn dungeon_master_outside_a_dungeon_does_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    let got = a.activate(&s, DUNGEON_MASTER).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05DD);
    assert!(s.step(|w| held(w, k)).is_empty());
    s.stop().await;
}

#[tokio::test]
async fn chip_box_trades_the_box_for_a_chip_for_dem_only() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, 16011000, 1);
    a.activate(&s, STR_BOX).await;
    assert_eq!(s.step(|w| held(w, k)), [16011000], "a non-DEM keeps the box");
    s.step(|w| w.pc_mut(k).unwrap().race = PcRace::Dem);
    let map = s.step(|w| std::mem::replace(&mut w.pc_mut(k).unwrap().map_id, 20080018));
    a.activate(&s, STR_BOX).await;
    assert_eq!(s.step(|w| held(w, k)), [16011000], "the box does not open in a World Tournament map");
    s.step(|w| w.pc_mut(k).unwrap().map_id = map);
    a.activate(&s, STR_BOX).await;
    let got = s.step(|w| held(w, k));
    assert!(got.len() == 1 && STR_POOL.contains(&got[0]), "{got:?}");
    s.stop().await;
}

#[tokio::test]
async fn dem_skill_box_gives_the_chosen_chip() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().race = PcRace::Dem);
    give(&s, k, 16018100, 2);
    has(&a.activate(&s, ZWEI_BOX).await, 0x05F6);
    a.select(2).await;
    assert_eq!(s.step(|w| (count(w, k, 16018100), count(w, k, 85400200))), (1, 1));
    // "Cancel" keeps the box
    a.activate(&s, ZWEI_BOX).await;
    a.select(4).await;
    assert_eq!(s.step(|w| count(w, k, 16018100)), 1);
    // security: the box dropped while the menu is open gives no chip
    a.activate(&s, ZWEI_BOX).await;
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(16018100, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
    a.select(1).await;
    assert_eq!(s.step(|w| count(w, k, 85402100)), 0);
    s.stop().await;
}

#[tokio::test]
async fn skill_card_box_gives_its_scrolls() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    a.activate(&s, PLUM_BOX).await;
    assert!(s.step(|w| held(w, k)).is_empty(), "nothing without the box");
    give(&s, k, 16004401, 1);
    a.activate(&s, PLUM_BOX).await;
    let n: u32 = s.step(|w| SKILL_SCROLLS.iter().map(|&i| count(w, k, i)).sum());
    assert_eq!((n, s.step(|w| count(w, k, 16004401))), (5, 0));
    s.stop().await;
}

#[tokio::test]
async fn partner_boxes_trade_for_one_partner() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, 20050599, 1);
    give(&s, k, 16002802, 1);
    a.activate(&s, FUN_BOX).await;
    a.activate(&s, TICKET).await;
    let got = s.step(|w| held(w, k));
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(FUN_POOL.contains(&got[0]) || FUN_POOL.contains(&got[1]), "{got:?}");
    assert!(got.iter().any(|i| RIDE.contains(i) || HEART.contains(i)), "{got:?}");
    s.stop().await;
}

#[tokio::test]
async fn emergency_summon_needs_a_leader() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, 16004902, 1);
    give(&s, k, 16004952, 1);
    has(&a.activate(&s, PARTY_SUMMON).await, 0x03F7);
    has(&a.activate(&s, RING_SUMMON).await, 0x03F7);
    assert_eq!(s.step(|w| (count(w, k, 16004902), count(w, k, 16004952))), (1, 1));
    s.stop().await;
}

#[tokio::test]
async fn summon_monster_takes_the_item_and_spawns_outside_towns() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, 29002100, 1);
    let mobs = |w: &lumeris_map_core::world::World| {
        w.maps[&FIXTURE_MAP]
            .actors_by_id
            .values()
            .filter(|&&m| matches!(&w.resolve(m).unwrap().actor, lumeris_db::actor::Actor::Mob(b) if SUMMON_POOL.contains(&b.mob_id())))
            .count()
    };
    let healing = lumeris_db::map::MapFlags::HEALING.0 as u32;
    let town = s.step(|w| lumeris_map_core::world::flags::map_has_flag(w, FIXTURE_MAP, healing));
    a.activate(&s, SUMMON_S).await;
    let (item, spawned) = s.step(|w| (count(w, k, 29002100), mobs(w)));
    if town {
        assert_eq!((item, spawned), (1, 0));
    } else {
        assert_eq!((item, spawned), (0, 1));
    }
    s.stop().await;
}

/// `instance_of` holds only for a live instance its creator made: not for another character, a permanent map or a
/// deleted id.
#[tokio::test]
async fn instance_of_checks_creator_and_liveness() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let a = enter(&s, "instowner").await;
    let b = enter(&s, "instother").await;
    let (ka, kb) = (a.key(&s), b.key(&s));
    s.step(|w| {
        use lumeris_map_core::world::instance::{InstanceCreator, create_map_instance, delete_map_instance};
        let (ca, cb) = (w.pc(ka).unwrap().char_id, w.pc(kb).unwrap().char_id);
        let id = create_map_instance(w, InstanceCreator::Pc(ka), FIXTURE_MAP, FIXTURE_MAP, 1, 1, false, 999, false);
        assert!(id != 0);
        assert!(bases::instance_of(w, id as i32, ca));
        assert!(!bases::instance_of(w, id as i32, cb));
        assert!(!bases::instance_of(w, FIXTURE_MAP as i32, ca));
        assert!(!bases::instance_of(w, 0, ca));
        assert!(delete_map_instance(w, id));
        assert!(!bases::instance_of(w, id as i32, ca));
    });
    s.stop().await;
}
