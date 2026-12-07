//! Katy quest series, Sumireko part on the real server: Momoko's warp, the machines' one-time remark and Riro's
//! escape into the second underground room.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Neko_03;
use lumeris_scripts_quests::katy_quest_series_sumireko_2::EVENTS;
use support::*;

const MOMOKO: u32 = 11001091;
const ROBOT: u32 = 11001106;
const RIRO: u32 = 11001083;
const AI_PET: u32 = 10017903;
const EAST_PLAINS: u32 = 10025000;
/// The template of the instance Riro opens.
const SECOND_ROOM: u32 = 50008000;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[EAST_PLAINS, SECOND_ROOM]).await
}

fn quest(s: &TestServer, k: ActorKey, steps: &[Neko_03]) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.a_mask.set_flag(Neko_03::SumirekoQuestStarted, true);
        for &f in steps {
            pc.c_mask.set_flag(f, true);
        }
    });
}

fn map_of(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().map_id)
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (MOMOKO, "Script.M50006000.S11001091"),
        (11001106, "Script.M50007000.S11001106"),
        (11001107, "Script.M50007000.S11001107"),
        (11001108, "Script.M50007000.S11001108"),
        (11001104, "Script.M50007000.S11001104"),
        (11001105, "Script.M50007000.S11001105"),
        (11001100, "Script.M50007000.S11001100"),
        (11001101, "Script.M50007000.S11001101"),
        (11001102, "Script.M50007000.S11001102"),
        (11001103, "Script.M50007000.S11001103"),
        (RIRO, "Script.M50007000.S11001083"),
        (11001115, "Script.M50008000.S11001115"),
        (11001116, "Script.M50008000.S11001116"),
        (11001117, "Script.M50008000.S11001117"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// Started out of order, Momoko only stares: no flag and no warp. In order she sets her step and sends the PC away.
#[tokio::test]
async fn momoko_needs_the_marsha_step() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "sumi_momoko").await;
    let k = a.key(&s);

    has(&a.activate(&s, MOMOKO).await, 0x05DD);
    assert!(!flag(&s, k, Neko_03::TalkedToMomokoOnAirship));
    assert_eq!(map_of(&s, k), FIXTURE_MAP);

    quest(&s, k, &[Neko_03::TalkedToMarshaOnAirship]);
    a.activate(&s, MOMOKO).await;
    assert!(flag(&s, k, Neko_03::TalkedToMomokoOnAirship));
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == EAST_PLAINS).await;
}

/// The machines' remark comes once: the first look sets the flag and the cat spirit speaks, a second look only shows
/// the machine's line.
#[tokio::test]
async fn robot_remark_comes_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "sumi_robot").await;
    let k = a.key(&s);
    give(&s, k, AI_PET, 1);

    let first = a.activate(&s, ROBOT).await;
    assert!(flag(&s, k, Neko_03::FoundRobot));
    let second = a.activate(&s, ROBOT).await;
    has(&second, 0x05DD);
    assert!(first.len() > second.len(), "{:04X?} vs {:04X?}", ops(&first), ops(&second));
}

/// Riro sets his step, a private instance of the second underground room is made and the PC lands in it.
#[tokio::test]
async fn riro_opens_the_second_room() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "sumi_riro").await;
    let k = a.key(&s);

    a.activate(&s, RIRO).await;
    assert!(flag(&s, k, Neko_03::FoundRiro));
    let inst = s.step(|w| w.pc(k).unwrap().c_int["Neko_03_Map3"]);
    assert_ne!(inst, 0);
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == inst as u32).await;
}
