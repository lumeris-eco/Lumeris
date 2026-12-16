//! Skill helpers: cast times, vessel display, MP/SP charge, push back, plus the target / range checks of skill_util.
#![cfg(feature = "testkit")]

use std::sync::{Arc, OnceLock};

use lumeris_db::actor::Actor;
use lumeris_db::data::{DataConfig, DataRoot, GameData, LoadCx};
use lumeris_db::global::{AbnormalStatus, PcJob};
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::{Skill, SkillData};
use lumeris_map_core::combat::additions::{self, AdditionCore, BaseKind, Buff, Class};
use lumeris_map_core::combat::damage::AttackResult;
use lumeris_map_core::combat::skill_util::{self as su, DefaultAdditions};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, op};
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::rng::RngTest;
use lumeris_map_core::world::{HandlerKind, World};

/// In the BLADEMASTER tree of the test skill list; GLADIATOR is that tree's rebirth job.
const X: u32 = 2116;
const Y: u32 = 2999;

/// Fixture data plus a one-skill BLADEMASTER tree, installed before any `TestWorld`.
fn tw() -> TestWorld {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("lumeris-skill-util-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("DB")).unwrap();
        let xml = format!("<SkillList><Skills Job=\"BLADEMASTER\"><SkillID JobLV=\"1\">{X}</SkillID></Skills></SkillList>");
        std::fs::write(dir.join("DB/SkillList.xml"), xml).unwrap();
        let (root, cfg) = (DataRoot::new(&dir), DataConfig::from_labels("utf-8", "shift_jis").unwrap());
        let mut gd: GameData = fixture();
        gd.skills = lumeris_db::skill::load(&mut LoadCx::new(&root, &cfg), &gd.partners).unwrap();
        lumeris_db::data::install(gd);
    });
    TestWorld::new()
}

fn mob(w: &mut World, x: i16, y: i16) -> ActorKey {
    let mut a = Actor::Mob(Box::default());
    (a.map_id, a.x, a.y, a.hp, a.max_hp) = (FIXTURE_MAP, x, y, 100, 100);
    let k = insert_actor(w, a, HandlerKind::Mob);
    register_actor(w, k, FIXTURE_MAP);
    current_key(w, k).unwrap_or(k)
}

fn pc(t: &mut TestWorld, x: i16, hp: u32) -> (lumeris_map_core::ids::SessionId, ActorKey) {
    let (sid, k) = t.add_pc(FIXTURE_MAP, x, 10050);
    let a = t.w.actor_mut(k).unwrap();
    (a.hp, a.max_hp, a.invisible) = (hp, 100, false);
    (sid, k)
}

#[test]
fn enum_regi_is_integer_division() {
    let mut t = tw();
    let (_, s) = pc(&mut t, 10050, 100);
    let d = mob(&mut t.w, 10150, 10050);
    t.w.actor_mut(d).unwrap().abnormal[AbnormalStatus::Stun] = 50;
    t.w.rng_test = RngTest::strict([59]);
    assert!(su::can_addition_apply_default(&mut t.w, s, d, DefaultAdditions::Stun, 60));
    assert_eq!(t.w.rng_test.args(), vec![(0, 99)]);
}

#[test]
fn full_resist_draws_nothing() {
    let mut t = tw();
    let (_, s) = pc(&mut t, 10050, 100);
    let d = mob(&mut t.w, 10150, 10050);
    t.w.actor_mut(d).unwrap().abnormal[AbnormalStatus::Stun] = 100;
    t.w.rng_test = RngTest::strict([]);
    assert!(!su::can_addition_apply_default(&mut t.w, s, d, DefaultAdditions::Stun, 60));
    assert!(t.w.rng_test.args().is_empty());
}

#[test]
fn regi_addition_tenths_the_rate() {
    let mut t = tw();
    let (_, s) = pc(&mut t, 10050, 100);
    let d = mob(&mut t.w, 10150, 10050);
    additions::apply(&mut t.w, d, Buff::new(AdditionCore::new("SleepRegi", BaseKind::Buff, None, 10_000, 0), Class::DefaultBuff));
    t.w.rng_test = RngTest::strict([4]);
    assert!(su::can_addition_apply(&mut t.w, s, d, "Sleep", 50));
    t.w.rng_test = RngTest::strict([5]);
    assert!(!su::can_addition_apply(&mut t.w, s, d, "Sleep", 50));
}

#[test]
fn pc_cast_time() {
    assert_eq!(su::pc_cast_delay(2000, false, 0, 800), 500);
    let d = su::pc_cast_delay(2000, true, 300, 0);
    assert_eq!(d, 1400);
    // delay_cancel_list 50 as `on_skill_cast` applies it
    assert_eq!(lumeris_map_core::combat::numcast::cast_u32_f32(d as f32 * (1.0 - 50f32 / 100.0)), 700);
}

#[test]
fn mob_cast_time() {
    assert_eq!(su::mob_cast_delay(3000, 500), 1500);
    assert_eq!(su::mob_cast_delay(3000, 1200), 4_294_966_696);
}

fn be32(p: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(p[at..at + 4].try_into().unwrap())
}

#[test]
fn show_vessel_alive() {
    let mut t = tw();
    let (sid, a) = pc(&mut t, 10050, 100);
    t.sent(sid);
    t.step(|w| su::show_vessel(w, a, 50, 0, 0, AttackResult::Hit));
    let p = t.sent(sid);
    // item active 0x09C7 (target actor 0 is not the viewer), flag HP_DAMAGE; item 10000000 is not in the fixture items
    assert_eq!(op(&p[0]), 0x09C7);
    assert_eq!(be32(&p[0], 45), 0x0001);
    assert!(p[1..].iter().all(|x| op(x) != 0x0FA1));
}

#[test]
fn show_vessel_dead() {
    let mut t = tw();
    let (sid, a) = pc(&mut t, 10050, 0);
    let (vid, _) = pc(&mut t, 10150, 100);
    t.sent(sid);
    t.sent(vid);
    t.step(|w| su::show_vessel(w, a, 50, 0, 0, AttackResult::Hit));
    let mine = t.sent(sid);
    assert_eq!(op(&mine[0]), 0x09C7);
    assert_eq!(be32(&mine[0], 45), 0x6001);
    assert!(mine.iter().all(|x| op(x) != 0x0FA1), "self gets no Attack copy");
    let theirs = t.sent(vid);
    let atk = theirs.iter().find(|x| op(x) == 0x0FA1).expect("viewer gets the Attack");
    assert_eq!(be32(atk, 35), 0x6001);
}

#[test]
fn reset_skill_rebirth_filters_by_tree() {
    let mut t = tw();
    let (sid, k) = pc(&mut t, 10050, 100);
    let sk = |id, level| Skill { data: Arc::new(SkillData { id, ..Default::default() }), level, ..Default::default() };
    let p = t.w.pc_mut(k).unwrap();
    p.job = PcJob::GLADIATOR;
    assert!(p.rebirth());
    for (id, lv) in [(X, 3), (Y, 2)] {
        p.skills2_1.insert(id, sk(id, lv));
        p.skills2.insert(id, sk(id, lv));
    }
    lumeris_map_core::combat::skill::reset_skill(&mut t.w, sid, 2);
    let p = t.w.pc(k).unwrap();
    assert_eq!(p.skill_point2x(), 5);
    assert!(!p.skills2_1.contains_key(&X) && !p.skills2.contains_key(&X));
    assert!(p.skills2_1.contains_key(&Y) && p.skills2.contains_key(&Y));
}

#[test]
fn target_and_range_checks() {
    let mut t = tw();
    let (_, s) = pc(&mut t, 10050, 100);
    let (_, other) = pc(&mut t, 10150, 100);
    let m = mob(&mut t.w, 10050, 20050);
    assert!(su::check_valid_attack_target(&t.w, s, m));
    assert!(!su::check_valid_attack_target(&t.w, s, s));
    // no arena / knight mode: PvP refused
    assert!(!su::check_valid_attack_target(&t.w, s, other));
    // intentional: same column, 100 cells away on y, is "in range" 200
    assert!(su::is_in_range(&t.w, s, m, 200));
}

/// A combat NPC a PC owns is the players' ally: players leave it alone, hostile mobs may attack it.
#[test]
fn pc_ally_combat_npc_is_no_player_target() {
    let mut t = tw();
    let (_, s) = pc(&mut t, 10050, 100);
    let foe = mob(&mut t.w, 10050, 20050);
    let ally = mob(&mut t.w, 10050, 20150);
    if let Some(m) = t.w.resolve_mut(ally).and_then(|a| a.actor.as_mob_mut()) {
        (m.another_id, m.owner) = (10006100, Some(s));
    }
    assert!(su::is_pc_ally_npc(&t.w, ally));
    assert!(!su::is_pc_ally_npc(&t.w, foe));
    assert!(!su::check_valid_attack_target(&t.w, s, ally));
    assert!(su::check_valid_attack_target(&t.w, foe, ally));
    assert!(su::check_valid_attack_target(&t.w, s, foe));
}

/// The MP/SP charge when a cast completes, worked out by hand: MP 100 / SP 50 with HarvestMaster lv 2 → 100 × 0.9
/// truncated to u16 = 90, 50 × 0.9 = 45; EnergyExcess lv 2 on the reduced cost → 90 + (90 × 0.16 truncated) = 104.
/// An EnergyExcess level outside the table charges nothing: the cast stops before the deduction.
#[test]
fn charge_on_reduced_cost() {
    use lumeris_map_core::events::{SkillArg, SkillArgType};
    let mut t = tw();
    let (sid, k) = pc(&mut t, 10050, 100);
    let data = SkillData { id: 990_100, mp: 100, sp: 50, active: true, ..Default::default() };
    let skill = Skill { data: Arc::new(data), level: 1, ..Default::default() };
    // The buff starts run `calc_status` on the PC, so the pools are set after them.
    for n in ["HarvestMaster", "EnergyExcess"] {
        additions::apply(&mut t.w, k, Buff::new(AdditionCore::new(n, BaseKind::Buff, None, 60_000, 0), Class::DefaultBuff));
    }
    let p = t.w.pc_mut(k).unwrap();
    (p.mp, p.max_mp, p.sp, p.max_sp) = (1000, 1000, 1000, 1000);
    p.status.harvest_master_lv = 2;
    p.t_int["EnergyExcess"] = 2;
    let id = t.w.resolve(k).unwrap().actor.actor_id.0;
    let arg = SkillArg { arg_type: SkillArgType::Cast, s_actor: id, d_actor: id, skill: Some(skill), use_mpsp: true, ..Default::default() };
    t.step(|w| lumeris_map_core::combat::skill::on_skill_cast_complete(w, sid, arg.clone()));
    let p = t.w.pc(k).unwrap();
    assert_eq!((p.mp, p.sp), (1000 - 104, 1000 - 45));
    t.w.pc_mut(k).unwrap().t_int["EnergyExcess"] = 6;
    t.step(|w| lumeris_map_core::combat::skill::on_skill_cast_complete(w, sid, arg));
    let p = t.w.pc(k).unwrap();
    assert_eq!((p.mp, p.sp), (1000 - 104, 1000 - 45));
}

/// Push back: dest on ori's tile draws R1 dx, R2 dy until one is non-zero (inclusive -1..1), then steps.
#[test]
fn push_back_redraws_until_moved() {
    let mut t = tw();
    let (_, s) = pc(&mut t, 10050, 100);
    let d = mob(&mut t.w, 10050, 10050);
    let (x0, y0) = t.w.resolve(d).map(|m| (m.actor.x, m.actor.y)).unwrap();
    t.w.rng_test = RngTest::strict([0, 0, 1, -1]);
    su::push_back(&mut t.w, s, d, 2);
    assert_eq!(t.w.rng_test.args(), vec![(-1, 1); 4]);
    let a = &t.w.resolve(d).unwrap().actor;
    // two tiles east and two north (8-bit y grows southward)
    assert_eq!((a.x - x0, a.y - y0), (200, 200));
}
