//! Shared kill and partner rules: possession exp share, `death_penalty`, `process_wrp`, the golem gather roll, and
//! AutoCast (PC, mob, partner, other casters), its link timing and the parked-task re-arm.

use std::cell::RefCell;
use std::sync::{Arc, Once};
use std::time::Duration;

use lumeris_db::actor::{Actor, ActorMob, ActorPartner, ActorPet};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::{Dup, GameData, gd};
use lumeris_db::global::PcRace;
use lumeris_db::ids::{ActorKey, PartyId};
use lumeris_db::item::{ContainerType, EquipSlot, Item};
use lumeris_db::map::MapFlags;
use lumeris_db::marionette::Marionette;
use lumeris_db::mob::MobData;
use lumeris_db::treasure::{TreasureGroup, TreasureItem};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::autocast;
use lumeris_map_core::combat::exp::{apply_exp, apply_kill_exp, possession_factor};
use lumeris_map_core::combat::penalty::{death_penalty, process_wrp};
use lumeris_map_core::events::{AutoCastInfo, SkillArg};
use lumeris_map_core::hooks::{AiHooks, Hooks};
use lumeris_map_core::ids::{SessionId, TaskId};
use lumeris_map_core::sched::MapTask;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, op};
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::{HandlerKind, World};
use tokio::time::Instant;

const DOM_MAP: u32 = 10023100;
const NO_GATHER_MAP: u32 = 10023101;
const SWORD: u32 = 9200;
const GOLEM_CAN: u32 = 9101;
const GOLEM_CANNOT: u32 = 9102;
const HERB: u32 = 9300;
const BUFF_CHANGE: u16 = 0x157C;

/// The rows of the game's EXP.csv the vectors reach, inlined so the tests run without the game data directory.
const EXP_CSV: &str = "1,0,0,0,0,0,0\n2,55,165,55,318,951,125000000\n3,155,465,155,781,2343,251250000\n\
4,346,1038,346,1591,4773,378762500\n5,672,2016,672,2738,8214,507550125\n6,1161,3483,1161,4922,14766,637625626\n\
7,1827,5481,1827,8428,25284,769652260\n8,2698,8094,2698,13241,39723,903659293\n\
9,4003,12009,4003,20786,62358,1039676432\n10,5627,16881,5627,33614,100842,1177733828\n\
11,7690,23070,7690,53794,165418,1317862085\n12,10251,30753,10251,78757,245299,1461493548\n\
13,13471,40413,13471,109167,327507,1608715798\n14,17596,52788,17596,153165,459501,1759618604\n\
15,22898,68694,22898,218820,656466,1914293980\n16,29749,89247,29749,311355,934071,2072836241\n\
49,3971811,11915434,3971811,158165559,620415844,17714505012\n50,4375772,13127317,4375772,181128184,712266344,18789024211\n\
51,4810301,14430905,0,0,0,19922641966\n52,5276716,15923435,0,0,0,21112940609\n53,5776346,17522251,0,0,0,22362754184\n\
54,6310531,19231646,0,0,0,23675058438\n55,6880622,21055941,0,0,0,25052977905\n56,7487987,22999491,0,0,0,26499793345\n\
57,8133981,25066691,0,0,0,28018949557\n58,8820006,27261971,0,0,0,29614063580\n59,9547451,29589795,0,0,0,31288933304\n\
60,10317762,32054791,0,0,0,33047546514\n61,11132436,34906151,0,0,0,34894090384\n62,11993021,37918199,0,0,0,36823728728\n\
80,37859237,131344014,0,0,0,90650091937\n81,40135881,139995261,0,0,0,95014737976\n82,42568056,149237527,0,0,0,99562699149\n\
109,2356408736,4764318880,0,0,0,290334565196\n110,2704303332,5268766044,0,0,0,300721678506\n\
111,3077932048,5792347444,0,0,0,311628147481\n";

thread_local! {
    /// `(skill id, when)` of every mob cast the test hook saw.
    static CASTS: RefCell<Vec<(u32, Instant)>> = const { RefCell::new(Vec::new()) };
}

struct Idle;

impl MapTask for Idle {
    fn name(&self) -> &str {
        "SkillCast"
    }
    fn call(&mut self, _: &mut World, _: TaskId) -> HResult {
        Ok(())
    }
}

/// Stand-in for the mob AI cast: skill 1 starts a cast with a cast time, 2 completes inline, anything else aborts
/// silently.
fn test_cast(w: &mut World, mob: ActorKey, id: u32, _: u8, _: u32, _: i16, _: i16) -> bool {
    CASTS.with(|c| c.borrow_mut().push((id, Instant::now())));
    match id {
        1 => w.add_task(mob, "SkillCast", Box::new(Idle), 1_000_000, 0).is_some(),
        2 => {
            autocast::on_cast_complete(w, mob, &SkillArg::default());
            true
        }
        _ => false,
    }
}

fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut gd: GameData = fixture();
        gd.exp = lumeris_db::exp::ExpTable::parse(EXP_CSV, "EXP.csv").0;
        let base = gd.maps.maps[&FIXTURE_MAP].clone();
        let mut fm = base.clone();
        fm.gather_interval[0] = 60;
        gd.maps.maps.insert(FIXTURE_MAP, fm);
        let mut dom = base.clone();
        (dom.id, dom.flags) = (DOM_MAP, MapFlags::DOMINION);
        gd.maps.maps.insert(DOM_MAP, dom);
        let mut none = base;
        none.id = NO_GATHER_MAP;
        gd.maps.maps.insert(NO_GATHER_MAP, none);
        let row = |id: u32, ty: &str, marionette: u32| {
            let mut f = vec!["0".to_string(); 171];
            (f[0], f[5], f[167]) = (id.to_string(), ty.into(), marionette.to_string());
            f.join(",")
        };
        let csv =
            [row(SWORD, "SWORD", 0), row(GOLEM_CAN, "GOLEM", 1), row(GOLEM_CANNOT, "GOLEM", 2), row(HERB, "USE", 0)]
                .join("\n");
        gd.items.items.add_csv("t.csv", &csv, &Default::default());
        let mut can = Marionette { id: 1, ..Default::default() };
        can.gather[0] = true;
        gd.marionettes.items.insert(1, can, Dup::FirstWins);
        gd.marionettes.items.insert(2, Marionette { id: 2, ..Default::default() }, Dup::FirstWins);
        let g = TreasureGroup {
            name: "Gather_Plant".into(),
            items: vec![TreasureItem { id: HERB, rate: 1, count: 1 }],
            total_rate: 1,
        };
        gd.treasure.0.insert("Gather_Plant".into(), g, Dup::FirstWins);
        lumeris_db::data::install(gd);
        let cfg = lumeris_map_core::config::Config { exp_rate: 100, quest_rate: 100, ..Default::default() };
        lumeris_map_core::config::install(cfg);
        let ai = AiHooks { cast_skill: test_cast, ..Hooks::NOOP.ai };
        lumeris_map_core::hooks::install(Hooks { ai, ..Hooks::NOOP });
    });
}

fn world() -> TestWorld {
    install();
    TestWorld::new()
}

fn put(w: &mut World, a: Actor, h: HandlerKind, map: u32) -> ActorKey {
    if !w.maps.contains_key(&map) {
        lumeris_map_core::world::instance::load_maps(w, &[map]);
    }
    let k = insert_actor(w, a, h);
    assert!(register_actor(w, k, map));
    let k = current_key(w, k).expect("registered");
    w.actor_mut(k).unwrap().invisible = false;
    k
}

/// A PC that sees the test actors (and itself) for BUFF_CHANGE counts.
fn viewer(t: &mut TestWorld) -> (SessionId, ActorKey) {
    let (sid, k) = t.add_pc(FIXTURE_MAP, 100, 100);
    let a = t.w.actor_mut(k).unwrap();
    (a.invisible, a.sight_range) = (false, 10000);
    t.sent(sid);
    (sid, k)
}

fn mob_at(w: &mut World, x: i16, y: i16) -> ActorKey {
    let mut m = ActorMob { base_data: Some(Arc::new(MobData { id: 10010100, speed: 410, ..Default::default() })), ..Default::default() };
    (m.x, m.y, m.hp, m.max_hp) = (x, y, 100, 100);
    put(w, Actor::Mob(Box::new(m)), HandlerKind::Mob, FIXTURE_MAP)
}

fn has_text(packets: &[Vec<u8>], text: &str) -> bool {
    packets.iter().any(|p| p.windows(text.len()).any(|w| w == text.as_bytes()))
}

fn count(packets: &[Vec<u8>], opcode: u16) -> usize {
    packets.iter().filter(|p| op(p) == opcode).count()
}

fn chain(links: &[(u32, i32)]) -> SkillArg {
    let auto_cast = links
        .iter()
        .map(|&(skill_id, delay)| AutoCastInfo { skill_id, level: 1, delay, x: 10, y: 12 })
        .collect();
    SkillArg { auto_cast, ..Default::default() }
}

fn cannot_move(w: &World, k: ActorKey) -> bool {
    w.resolve(k).is_some_and(|a| a.actor.buff.test(BuffFlag::CannotMove))
}

fn has_task(w: &World, k: ActorKey, name: &str) -> bool {
    w.actor_rt(k).is_ok_and(|rt| rt.tasks.contains_key(name))
}

// ---- death_penalty ----

fn field_pc(t: &mut TestWorld, map: u32) -> (SessionId, ActorKey) {
    let (sid, k) = t.add_pc(map, 100, 100);
    let p = t.w.pc_mut(k).unwrap();
    p.set_level(10);
    p.set_job_level1(10);
    t.sent(sid);
    (sid, k)
}

#[test]
fn death_penalty_field() {
    let mut t = world();
    let (sid, k) = field_pc(&mut t, FIXTURE_MAP);
    let p = t.w.pc_mut(k).unwrap();
    (p.cexp, p.jexp) = (6000, 5700);
    death_penalty(&mut t.w, k);
    let p = t.w.pc(k).unwrap();
    assert_eq!((p.cexp, p.jexp), (5794, 5659));
    assert!(t.sent(sid).len() >= 2, "send_exp + send_player_level");
    for (c, want) in [(5700, 5627), (100, 5627)] {
        t.w.pc_mut(k).unwrap().cexp = c;
        death_penalty(&mut t.w, k);
        assert_eq!(t.w.pc(k).unwrap().cexp, want, "cexp {c}");
    }
    t.sent(sid);
    let p = t.w.pc_mut(k).unwrap();
    (p.race, p.cexp) = (PcRace::Dem, 10000);
    death_penalty(&mut t.w, k);
    assert_eq!(t.w.pc(k).unwrap().cexp, 9000);
    assert!(t.sent(sid).is_empty(), "PA-26: DEM gets no packet");
}

#[cfg(feature = "testkit")]
#[test]
fn death_penalty_dominion_stats() {
    use lumeris_map_core::world::rng::RngTest;
    for (dex, draws, args, want) in [
        (10, [0, 0], [(0, 0), (0, 0)], (10, 10)),
        (12, [1, 0], [(0, 1), (0, 1)], (11, 11)),
    ] {
        let mut t = world();
        let (sid, k) = field_pc(&mut t, DOM_MAP);
        let race = t.w.pc(k).unwrap().race as u8;
        let s = lumeris_lib::startup::StartupSetting { str_: 10, dex: 10, int: 10, vit: 10, agi: 10, mag: 10, start_map: 0, x: 0, y: 0 };
        t.w.startup.insert(race, s);
        let p = t.w.pc_mut(k).unwrap();
        (p.str, p.dex, p.int, p.vit, p.agi, p.mag) = (12, dex, 10, 10, 10, 10);
        p.set_dominion_level(10);
        p.set_dominion_job_level(10);
        p.set_dominion_stats_point(2);
        (p.dominion_cexp, p.dominion_jexp) = (5000, 40000);
        t.sent(sid);
        t.w.rng_test = RngTest::strict(draws);
        death_penalty(&mut t.w, k);
        assert!(t.w.rng_test.script.is_empty());
        assert_eq!(t.w.rng_test.args(), args);
        let p = t.w.pc(k).unwrap();
        assert_eq!((p.str, p.dex), want);
        assert_eq!(p.dominion_stats_point(), 0);
        assert_eq!(p.dominion_level(), 9);
        assert_eq!(p.dominion_job_level(), 10, "40000 - 403 stays above exp(10, JLevel2)");
        assert_eq!(p.dominion_cexp, 5000 - 206);
        assert!(has_text(&t.sent(sid), "death penalty"));
    }
}

/// A running Hyper Mana Guardian window skips the Dominion death penalty.
#[test]
fn death_penalty_dominion_skipped_by_mana_guardian() {
    let mut t = world();
    let (_, k) = field_pc(&mut t, DOM_MAP);
    let now = chrono::Local::now().naive_local();
    lumeris_map_core::timed::boost::give_mana_guardian(&mut t.w, k, 16007400, 30, now);
    let p = t.w.pc_mut(k).unwrap();
    p.set_dominion_level(10);
    (p.dominion_cexp, p.dominion_jexp) = (5000, 40000);
    death_penalty(&mut t.w, k);
    let p = t.w.pc(k).unwrap();
    assert_eq!((p.dominion_level(), p.dominion_cexp, p.dominion_jexp), (10, 5000, 40000));
}

// ---- process_wrp ----

#[test]
fn t21_process_wrp() {
    let mut t = world();
    let (_, src) = t.add_pc(FIXTURE_MAP, 100, 100);
    let (_, dst) = t.add_pc(FIXTURE_MAP, 120, 100);
    for (d, want) in [(10, 8), (2, 0)] {
        t.w.pc_mut(src).unwrap().set_wrp(0);
        t.w.pc_mut(dst).unwrap().set_wrp(d);
        process_wrp(&mut t.w, src, dst);
        assert_eq!(t.w.pc(src).unwrap().wrp(), 5);
        assert_eq!(t.w.pc(dst).unwrap().wrp(), want);
    }
}

fn party(t: &mut TestWorld, members: &[ActorKey]) {
    let mut p = lumeris_db::social::party::Party { id: PartyId(1), ..Default::default() };
    for &k in members {
        let pc = t.w.pc_mut(k).unwrap();
        pc.party_id = Some(PartyId(1));
        p.new_member(lumeris_db::social::MemberRef { char_id: pc.char_id, name: pc.name.clone(), job: pc.job });
    }
    t.w.social.parties.insert(PartyId(1), p);
}

#[test]
fn process_wrp_party() {
    let mut t = world();
    let (_, src) = t.add_pc(FIXTURE_MAP, 100, 100);
    let (_, m2) = t.add_pc(FIXTURE_MAP, 200, 100);
    let (_, m3) = t.add_pc(FIXTURE_MAP, 300, 100);
    let (_, dst) = t.add_pc(FIXTURE_MAP, 120, 100);
    party(&mut t, &[src, m2, m3]);
    t.w.pc_mut(dst).unwrap().set_wrp(10);
    process_wrp(&mut t.w, src, dst);
    for k in [src, m2, m3] {
        assert_eq!(t.w.pc(k).unwrap().wrp(), 1, "5 / 3 valid");
    }
    assert_eq!(t.w.pc(dst).unwrap().wrp(), 8);
}

/// No valid member (all further than 1200 from the victim) skips the share; it never divides by 0.
#[test]
fn process_wrp_no_valid_member() {
    let mut t = world();
    let (_, src) = t.add_pc(FIXTURE_MAP, 2000, 100);
    let (_, dst) = t.add_pc(FIXTURE_MAP, 100, 100);
    party(&mut t, &[src]);
    t.w.pc_mut(dst).unwrap().set_wrp(10);
    process_wrp(&mut t.w, src, dst);
    assert_eq!(t.w.pc(src).unwrap().wrp(), 0);
    assert_eq!(t.w.pc(dst).unwrap().wrp(), 8);
}

// ---- possession share ----

fn possessed(t: &mut TestWorld, map: u32, host_lv: u8, poss_lv: u8) -> (ActorKey, SessionId, ActorKey) {
    let (_, host) = t.add_pc(map, 100, 100);
    let (psid, poss) = t.add_pc(map, 100, 100);
    t.w.pc_mut(host).unwrap().set_level(host_lv);
    t.w.pc_mut(poss).unwrap().set_level(poss_lv);
    let it: Item = gd().items.items.new_item(SWORD, true);
    let h = t.w.pc_mut(host).unwrap();
    h.inventory.add_item(ContainerType::RightHand, it, &gd().items.items).unwrap();
    let c = t.w.pc(poss).unwrap().char_id;
    t.w.pc_mut(host).unwrap().inventory.equipment_mut(EquipSlot::RightHand).unwrap().possessioned_actor = Some(c);
    t.sent(psid);
    (host, psid, poss)
}

#[test]
fn t22_possession_factor_table() {
    for (d, f) in [(101, 0.6), (91, 0.5), (61, 0.4), (31, 0.3), (10, 0.1), (-30, 0.1), (-35, 0.005), (-61, 0.001), (-91, 0.0001), (-100, 0.00001)] {
        assert_eq!(possession_factor(d), f, "d {d}");
    }
}

#[test]
fn possession_share_field() {
    for (poss_lv, pct, cexp, jexp, msg) in [
        (60, 1.0, 100, 50, "BaseEXP 100  JobEXP 50"),
        (81, 1.0, 300, 150, "BaseEXP 300  JobEXP 150"),
        (15, 1.0, 5, 2, "BaseEXP 5  JobEXP 2"),
        // intentional: the job number has no pct
        (60, 1.5, 150, 75, "BaseEXP 150  JobEXP 50"),
    ] {
        let mut t = world();
        let (host, psid, poss) = possessed(&mut t, FIXTURE_MAP, 50, poss_lv);
        apply_kill_exp(&mut t.w, host, 1000, 500, 1, pct);
        let p = t.w.pc(poss).unwrap();
        assert_eq!((p.cexp, p.jexp), (cexp, jexp), "possessor lv {poss_lv}, pct {pct}");
        assert!(has_text(&t.sent(psid), msg), "{msg}");
    }
}

/// intentional: on a Dominion map the possessor gets 10 % base, and the 10 % job share goes to the killer.
#[test]
fn possession_share_dominion() {
    let mut t = world();
    let (host, _, poss) = possessed(&mut t, DOM_MAP, 50, 60);
    apply_kill_exp(&mut t.w, host, 1000, 500, 1, 1.0);
    let p = t.w.pc(poss).unwrap();
    assert_eq!((p.dominion_cexp, p.dominion_jexp), (100, 0));
    assert_eq!(t.w.pc(host).unwrap().dominion_jexp, 50 + 500, "B-13 share + the killer's own kill exp");
}

/// Quest EXP fills page EXP like base EXP, and still does at the level cap where base EXP stops.
#[test]
fn quest_exp_fills_page_exp_at_cap() {
    let mut t = world();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 100, 100);
    lumeris_map_core::pc::actor::unlock_another(t.w.pc_mut(pc).unwrap());
    apply_exp(&mut t.w, pc, 1000, 0, 1.0);
    let p = t.w.pc(pc).unwrap();
    assert!(p.page_exp > 0);
    assert_eq!(p.page_exp, p.cexp);
    let (page, cexp) = (p.page_exp, p.cexp);
    t.w.pc_mut(pc).unwrap().set_level(110);
    apply_exp(&mut t.w, pc, 1000, 0, 1.0);
    let p = t.w.pc(pc).unwrap();
    assert_eq!((p.page_exp, p.cexp), (page * 2, cexp));
}

// ---- golem gather ----

#[cfg(feature = "testkit")]
fn golem(t: &mut TestWorld, map: u32, item: u32) -> (ActorKey, ActorKey) {
    let (_, owner) = t.add_pc(map, 100, 100);
    let mut g = lumeris_db::actor::ActorGolem {
        golem_type: lumeris_db::actor::GolemType::Plant,
        item: Some(gd().items.items.new_item(item, true)),
        owner_pc: Some(t.w.pc(owner).unwrap().char_id),
        ..Default::default()
    };
    (g.base.x, g.base.y) = (150, 150);
    let k = put(&mut t.w, Actor::Golem(Box::new(g)), HandlerKind::Null, map);
    lumeris_map_core::partner::tasks::start_golem_task(&mut t.w, k);
    (owner, k)
}

#[cfg(feature = "testkit")]
fn warehouse(w: &World, owner: ActorKey) -> u32 {
    let inv = &w.pc(owner).unwrap().inventory;
    inv.get_container(ContainerType::GolemWarehouse).iter().map(|i| u32::from(i.stack)).sum()
}

/// span 60 min: a gatherer that can gather rolls once per hour for 24 h (the last roll in the call that ends the
/// task), no det draw, one treasure draw each.
#[cfg(feature = "testkit")]
#[tokio::test(start_paused = true)]
async fn gather_rolls_for_24h() {
    let mut t = world();
    let (owner, k) = golem(&mut t, FIXTURE_MAP, GOLEM_CAN);
    t.w.rng_test.log.clear();
    t.advance(24 * 3600 * 1000 + 5000).await;
    assert_eq!(t.w.rng_test.args(), vec![(0, 0); 24]);
    assert_eq!(warehouse(&t.w, owner), 24);
    assert!(!has_task(&t.w, k, "GolemTask"));
}

/// A marionette that cannot gather the type rolls det in `0..99`: 10 gathers, 11 does not.
#[cfg(feature = "testkit")]
#[tokio::test(start_paused = true)]
async fn gather_cannot_det() {
    use lumeris_map_core::world::rng::RngTest;
    let mut t = world();
    let (owner, _) = golem(&mut t, FIXTURE_MAP, GOLEM_CANNOT);
    t.advance(3600 * 1000 - 60_000 - 1).await;
    t.w.rng_test = RngTest::strict([10, 0]);
    t.advance(60_001).await;
    assert!(t.w.rng_test.script.is_empty());
    assert_eq!(t.w.rng_test.args(), [(0, 99), (0, 0)]);
    assert_eq!(warehouse(&t.w, owner), 1);
    t.w.rng_test = RngTest::strict([11]);
    t.advance(3600 * 1000).await;
    assert!(t.w.rng_test.script.is_empty());
    assert_eq!(t.w.rng_test.args(), [(0, 99)]);
    assert_eq!(warehouse(&t.w, owner), 1);
}

/// span 0 (no interval for the type): the task ends at +24 h before the +2 days default, so nothing is gathered.
#[cfg(feature = "testkit")]
#[tokio::test(start_paused = true)]
async fn gather_no_interval() {
    let mut t = world();
    let (owner, k) = golem(&mut t, NO_GATHER_MAP, GOLEM_CAN);
    t.w.rng_test.log.clear();
    t.advance(3 * 86400 * 1000).await;
    assert!(t.w.rng_test.log.is_empty());
    assert_eq!(warehouse(&t.w, owner), 0);
    assert!(!has_task(&t.w, k, "GolemTask"));
}

// ---- AutoCast ----

/// The partner chain is dropped on its first run: key removed, CannotMove off, BUFF_CHANGE again.
#[tokio::test(start_paused = true)]
async fn autocast_partner_dropped() {
    let mut t = world();
    let (vsid, _) = viewer(&mut t);
    let mut a = ActorPartner::default();
    (a.x, a.y) = (110, 100);
    let k = put(&mut t.w, Actor::Partner(Box::new(a)), HandlerKind::Partner, FIXTURE_MAP);
    t.sent(vsid);
    autocast::on_cast_complete(&mut t.w, k, &chain(&[(5, 800)]));
    assert!(cannot_move(&t.w, k) && has_task(&t.w, k, "AutoCast"));
    assert_eq!(count(&t.sent(vsid), BUFF_CHANGE), 1);
    t.advance(0).await;
    assert!(!cannot_move(&t.w, k) && !has_task(&t.w, k, "AutoCast"));
    assert_eq!(count(&t.sent(vsid), BUFF_CHANGE), 1);
    CASTS.with(|c| assert!(c.borrow().is_empty(), "no chained skill is cast"));
}

/// A refused PC link (here an unknown skill) ends the chain: one draw over `0..i32::MAX` for the packet's random
/// value, key removed, CannotMove off, BUFF_CHANGE at creation and at the end.
#[cfg(feature = "testkit")]
#[tokio::test(start_paused = true)]
async fn autocast_pc_refused_link_aborts() {
    use lumeris_map_core::world::rng::RngTest;
    let mut t = world();
    let (sid, k) = viewer(&mut t);
    t.sent(sid);
    autocast::on_cast_complete(&mut t.w, k, &chain(&[(9999, 500)]));
    assert!(cannot_move(&t.w, k));
    t.w.rng_test = RngTest::strict([7]);
    t.advance(0).await;
    assert!(t.w.rng_test.script.is_empty());
    assert_eq!(t.w.rng_test.args(), [(0, i32::MAX)]);
    assert!(!cannot_move(&t.w, k) && !has_task(&t.w, k, "AutoCast"));
    assert_eq!(count(&t.sent(sid), BUFF_CHANGE), 2);
}

/// Re-arm: a link with a cast time parks the task; the mob's `on_skill_cast_complete` re-activates it after the
/// stored `info.delay`; the next link aborts silently, which ends the chain without a broadcast.
#[tokio::test(start_paused = true)]
async fn autocast_mob_parked_rearm_and_silent_abort() {
    let mut t = world();
    let (vsid, _) = viewer(&mut t);
    let m = mob_at(&mut t.w, 110, 100);
    t.sent(vsid);
    CASTS.with(|c| c.borrow_mut().clear());
    let arg = chain(&[(1, 500), (3, 0)]);
    autocast::on_cast_complete(&mut t.w, m, &arg);
    let id = t.w.actor_rt(m).unwrap().tasks["AutoCast"];
    t.advance(0).await;
    assert!(t.w.task_parked(id) && cannot_move(&t.w, m));
    t.advance(10_000).await;
    CASTS.with(|c| assert_eq!(c.borrow().len(), 1, "parked: no second link"));
    assert!(t.w.remove_task(m, "SkillCast"));
    autocast::on_cast_complete(&mut t.w, m, &arg);
    let t0 = Instant::now();
    t.advance(499).await;
    CASTS.with(|c| assert_eq!(c.borrow().len(), 1));
    t.advance(1).await;
    CASTS.with(|c| assert_eq!(c.borrow().iter().map(|e| (e.0, e.1 - t0)).collect::<Vec<_>>()[1], (3, Duration::from_millis(500))));
    assert!(!cannot_move(&t.w, m) && !has_task(&t.w, m, "AutoCast"));
    assert_eq!(count(&t.sent(vsid), BUFF_CHANGE), 1, "only the creation broadcast");
}

/// intentional: an inline completion re-activates the task before its due time is set to `info.delay`, so each link
/// waits the previous link's delay: links at +0, +0, +800, the end at +1100.
#[tokio::test(start_paused = true)]
async fn autocast_b9_inline_uses_previous_delay() {
    let mut t = world();
    let m = mob_at(&mut t.w, 110, 100);
    CASTS.with(|c| c.borrow_mut().clear());
    let t0 = Instant::now();
    autocast::on_cast_complete(&mut t.w, m, &chain(&[(2, 800), (2, 300), (2, 50)]));
    t.advance(0).await;
    t.advance(1099).await;
    assert!(has_task(&t.w, m, "AutoCast") && cannot_move(&t.w, m));
    t.advance(1).await;
    let at: Vec<Duration> = CASTS.with(|c| c.borrow().iter().map(|e| e.1 - t0).collect());
    assert_eq!(at, [0, 0, 800].map(Duration::from_millis));
    assert!(!has_task(&t.w, m, "AutoCast") && !cannot_move(&t.w, m));
}

/// A caster that is neither PC nor MOB (here a pet) is cleaned up at once and never stays frozen.
#[tokio::test(start_paused = true)]
async fn autocast_other_caster_cleaned_up() {
    let mut t = world();
    let mut p = ActorPet::default();
    (p.x, p.y) = (110, 100);
    let k = put(&mut t.w, Actor::Pet(Box::new(p)), HandlerKind::Pet, FIXTURE_MAP);
    autocast::on_cast_complete(&mut t.w, k, &chain(&[(1, 100)]));
    assert!(cannot_move(&t.w, k));
    t.advance(0).await;
    assert!(!cannot_move(&t.w, k) && !has_task(&t.w, k, "AutoCast"));
}

/// `autocast::cancel` (`cancel_skill_cast` while the chain waits): the parked chain ends.
#[tokio::test(start_paused = true)]
async fn autocast_cancel_ends_parked_chain() {
    let mut t = world();
    let m = mob_at(&mut t.w, 110, 100);
    autocast::on_cast_complete(&mut t.w, m, &chain(&[(1, 500), (1, 500)]));
    t.advance(0).await;
    assert!(cannot_move(&t.w, m));
    t.w.remove_task(m, "SkillCast");
    autocast::cancel(&mut t.w, m);
    assert!(!cannot_move(&t.w, m) && !has_task(&t.w, m, "AutoCast"));
}
