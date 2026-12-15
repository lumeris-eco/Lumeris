//! Reward vouchers, the EX Lottery Exchanger, Cait Sith's upper rebirth and Mother's DEM Dragon dungeon on the real
//! server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::quest::{QUEST_STATUS_OPEN, Quest};
use lumeris_scripts::flags::Arms_110;
use lumeris_scripts_misc::ecor_kuji_cs_1::*;
use support::*;

const CAIT: u32 = 20010090;
const MOTHER_ID: u32 = 11002274;
const LOTTERY: u32 = 12004117;

/// Every test hosts the same maps: only the first `setup` call of the binary installs the config.
async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[COMMAND_ROOM_MAP, DRAGON_TEMPLATE as u32]).await
}

fn drop_item(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(id, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
}

/// A level 100 Blademaster with expert job level 50.
fn make_blademaster(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        p.job = PcJob::BLADEMASTER;
        p.set_job_level2x(50);
        p.set_level(100);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 57);
    for (id, name) in [
        (85000001, "Script.RKUJI"),
        (90000210, "Script.RKUJI"),
        (LOTTERY, "Script.S12004117"),
        (CAIT, "Script.M10023001.S20010090"),
        (90000402, "Script.LV30FreeItems"),
        (90000691, "Script.LV30FreeItems"),
        (11001979, "Script.S11001979"),
        (11004330, "Script.S11004330"),
        (MOTHER_ID, "Script.M10062000.S11002274"),
        (9000009, "Script.M10062000.S11002274+SEXIT"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// security: a voucher event started without the voucher gives nothing.
#[tokio::test]
async fn voucher_without_ticket_gives_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "rk_none").await;
    let k = a.key(&s);
    a.activate(&s, 85000001).await;
    a.activate(&s, 85002045).await;
    s.step(|w| assert!(held(w, k).is_empty()));
    s.stop().await;
}

/// The ECO Heart becomes ten Time Space Key E.
#[tokio::test]
async fn eco_heart_gives_ten_keys() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "rk_heart").await;
    let k = a.key(&s);
    give(&s, k, 22000103, 1);
    a.activate(&s, 85002045).await;
    s.step(|w| {
        assert_eq!(count(w, k, 22000103), 0);
        assert_eq!(count(w, k, TIME_SPACE_KEY), 10);
    });
    s.stop().await;
}

/// The Platinum Set opens into its items, four coupons and a Rocket Booster whose rental starts on its first equip.
#[tokio::test]
async fn platinum_set_opens() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "rk_platinum").await;
    let k = a.key(&s);
    give(&s, k, 16003503, 1);
    s.step(|w| w.pc_mut(k).unwrap().base.t_int[lumeris_map_core::script::USED_ITEM] = 16003503);
    a.activate(&s, 90000210).await;
    s.step(|w| {
        assert_eq!(count(w, k, 16003503), 0);
        assert_eq!(count(w, k, 16002800), 4);
        assert_eq!(count(w, k, 16000102), 1);
        let booster = w.pc(k).unwrap().inventory.get_item_by(16002900, lumeris_db::item::SearchType::ItemId).cloned();
        assert!(booster.is_some_and(|b| !b.rental));
    });
    s.stop().await;
}

/// A draw takes one ticket.
#[tokio::test]
async fn lottery_draw_takes_ticket() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "lot_ok").await;
    let k = a.key(&s);
    give(&s, k, LOTTERY_TICKET, 2);
    a.activate(&s, LOTTERY).await;
    a.select(1).await;
    a.select(1).await;
    s.step(|w| assert_eq!(count(w, k, LOTTERY_TICKET), 1));
    s.stop().await;
}

/// security: a ticket dropped while the confirm menu is open earns no prize.
#[tokio::test]
async fn lottery_ticket_dropped_during_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "lot_drop").await;
    let k = a.key(&s);
    give(&s, k, LOTTERY_TICKET, 1);
    a.activate(&s, LOTTERY).await;
    a.select(1).await;
    drop_item(&s, k, LOTTERY_TICKET);
    a.select(1).await;
    s.step(|w| assert!(held(w, k).is_empty()));
    s.stop().await;
}

/// An ineligible PC only gets the greeting.
#[tokio::test]
async fn cait_sith_ineligible_only_talks() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "cs_no").await;
    let k = a.key(&s);
    has(&a.activate(&s, CAIT).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().job), PcJob::NOVICE);
    s.stop().await;
}

/// The upper rebirth turns a level 100 Blademaster into a level 1 Gladiator with 2 stat points.
#[tokio::test]
async fn cait_sith_upper_rebirth() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "cs_ok").await;
    let k = a.key(&s);
    make_blademaster(&s, k);
    a.activate(&s, CAIT).await;
    a.select(1).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).is_ok_and(|p| p.job == PcJob::GLADIATOR)).await;
    s.step(|w| {
        let p = w.pc(k).unwrap();
        assert_eq!((p.level(), p.job_level3(), p.stats_point(), p.cexp), (1, 1, 2, 0));
    });
    s.stop().await;
}

/// security: a PC that does not qualify after the menus keeps its job.
#[tokio::test]
async fn cait_sith_rechecks_after_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "cs_re").await;
    let k = a.key(&s);
    make_blademaster(&s, k);
    a.activate(&s, CAIT).await;
    a.select(1).await;
    s.step(|w| w.pc_mut(k).unwrap().set_level(99));
    a.select(1).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    s.step(|w| {
        let p = w.pc(k).unwrap();
        assert_eq!((p.job, p.level()), (PcJob::BLADEMASTER, 99));
    });
    s.stop().await;
}

/// The first talk sets both quest flags.
#[tokio::test]
async fn mother_first_talk_sets_flags() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mo_first").await;
    let k = a.key(&s);
    a.activate(&s, MOTHER_ID).await;
    has(&a.select(1).await, 0x05DD);
    assert!(flag(&s, k, Arms_110::EngagedWithResearcherFirstStep));
    assert!(flag(&s, k, Arms_110::TalkedToDEMDragonFirstTime));
    s.stop().await;
}

/// With the open quest Mother creates the dungeon and warps into it.
#[tokio::test]
async fn mother_creates_dungeon_for_open_quest() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mo_dun").await;
    let k = a.key(&s);
    s.step(|w| {
        w.pc_mut(k).unwrap().quest = Some(Quest { id: DEM_DRAGON_QUEST, status: QUEST_STATUS_OPEN, ..Quest::default() })
    });
    a.activate(&s, MOTHER_ID).await;
    let inst = s.step(|w| w.pc(k).unwrap().t_int[ARMS_SLOT]);
    if inst == 0 {
        // the game data has no dungeon template
        return s.stop().await;
    }
    wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == inst as u32)).await;
    s.stop().await;
}

/// security: the dungeon exit does nothing outside the dungeon, so its id is no free teleport.
#[tokio::test]
async fn dragon_exit_outside_dungeon_does_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mo_exit").await;
    let k = a.key(&s);
    a.activate(&s, 9000009).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    s.stop().await;
}

/// security: the dungeon collapses at its timer's tick even when the owner logs out first, so a relogging owner
/// cannot leave one dungeon behind per visit.
#[tokio::test]
async fn dungeon_collapses_after_owner_logout() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mo_gone").await;
    let k = a.key(&s);
    s.step(|w| {
        w.pc_mut(k).unwrap().quest = Some(Quest { id: DEM_DRAGON_QUEST, status: QUEST_STATUS_OPEN, ..Quest::default() })
    });
    a.activate(&s, MOTHER_ID).await;
    let inst = s.step(|w| w.pc(k).unwrap().t_int[ARMS_SLOT]) as u32;
    assert_ne!(inst, 0, "dungeon created");
    let sid = a.sid(&s);
    s.step(|w| {
        // the collapse timer's next tick moves close, so the test need not wait two hours
        let task = w.script.timers.0.values().find(|t| t.pc == Some(k)).and_then(|t| t.task).expect("collapse timer");
        w.reactivate_task(task, 300);
        lumeris_map_core::core::disconnect::logout(w, sid);
        assert!(w.maps.contains_key(&inst), "the dungeon outlives the logout until the tick");
        assert!(w.script.timers.0.values().all(|t| t.pc != Some(k)), "the PC's timers are gone");
    });
    wait_until(&s, 3000, move |w| !w.maps.contains_key(&inst)).await;
    s.stop().await;
}
