use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use lumeris_db::ids::ActorKey;
use lumeris_db::skill::{Skill, SkillData};
use lumeris_map_core::combat::additions::{self, AdditionCore, BaseKind, Buff, Class, FnBehavior};
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};
use lumeris_map_core::world::World;

use super::*;
use crate::registry::{Dict, Registry, SkillEntry};

const PASSIVE: u32 = 990_001;
const ACTIVE: u32 = 990_002;
static PROCS: AtomicUsize = AtomicUsize::new(0);

fn tc(_: &mut World, _: ActorKey, _: Option<ActorKey>, _: &mut SkillArg) -> i32 {
    0
}

fn passive_proc(w: &mut World, _s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    PROCS.fetch_add(1, Ordering::SeqCst);
    additions::apply(w, d, Buff::new(AdditionCore::new("TestPassive", BaseKind::Passive, None, 0, 0), Class::Passive));
}

fn active_proc(_: &mut World, _: ActorKey, _: ActorKey, _: &mut SkillArg, _: u8) {
    panic!("active skill must not be cast by the marionette grant");
}

static ROWS: &[&[SkillEntry]] = &[&[
    SkillEntry { id: PASSIVE, dict: Dict::Player, try_cast: tc, proc: passive_proc, before_cast: None, src: "test" },
    SkillEntry { id: ACTIVE, dict: Dict::Player, try_cast: tc, proc: active_proc, before_cast: None, src: "test" },
]];

fn skill(id: u32, active: bool) -> Skill {
    Skill { data: Arc::new(SkillData { id, active, lv: 1, ..Default::default() }), level: 1, ..Default::default() }
}

/// Marionette grant of a passive A and an active B, then the removal.
#[test]
fn marionette_add_remove() {
    crate::registry::set(Registry::build(&[ROWS]));
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
    grant(&mut t.w, pc, skill(PASSIVE, false));
    grant(&mut t.w, pc, skill(ACTIVE, true));
    let p = t.w.pc(pc).unwrap();
    assert!(p.skills.get(&PASSIVE).is_some_and(|s| s.no_save));
    assert!(p.skills.get(&ACTIVE).is_some_and(|s| s.no_save));
    assert_eq!(PROCS.load(Ordering::SeqCst), 1);
    assert!(additions::has(&t.w, pc, "TestPassive"));
    // remove_skill needs the id in game data; its body after that check is `pc.skills.remove`
    for id in [PASSIVE, ACTIVE] {
        t.w.pc_mut(pc).unwrap().skills.remove(&id);
    }
    cast_passive_skills(&mut t.w, pc);
    assert!(!additions::has(&t.w, pc, "TestPassive"));
    assert_eq!(PROCS.load(Ordering::SeqCst), 1);
}

/// A skill without a handler targets `d` and is initialised.
#[test]
fn skill_cast_without_handler_targets_d() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
    let (_, d) = t.add_pc(FIXTURE_MAP, 10150, 10050);
    let mut arg = SkillArg { skill: Some(skill(990_003, true)), ..Default::default() };
    skill_cast(&mut t.w, pc, d, &mut arg);
    assert_eq!(arg.affected_actors, vec![d]);
    assert_eq!(arg.flag.len(), 1);
}

fn invalid(_: &mut World, _: ActorKey, _: &mut AdditionCore) -> i32 {
    1
}

fn valid(_: &mut World, _: ActorKey, _: &mut AdditionCore) -> i32 {
    0
}

/// A DefaultBuff whose check answers non-zero is removed, the others stay.
#[test]
fn check_buff_valid_removes_invalid() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
    for (name, f) in [("Bad", invalid as fn(&mut World, ActorKey, &mut AdditionCore) -> i32), ("Good", valid)] {
        let mut b = Buff::new(AdditionCore::new(name, BaseKind::Buff, None, 10_000, 0), Class::DefaultBuff);
        b.beh.push(Box::new(FnBehavior { check_valid: Some(f), ..Default::default() }));
        additions::apply(&mut t.w, pc, b);
    }
    check_buff_valid(&mut t.w, pc);
    assert!(!additions::has(&t.w, pc, "Bad"));
    assert!(additions::has(&t.w, pc, "Good"));
}

/// A duration item: hp and sp positive, mp 0 → hp/sp_medicine set, Medicine1 and Medicine3 applied with
/// the item duration as lifetime; no Medicine2.
#[test]
fn medicine_item_applies_per_positive_stat() {
    let mut t = TestWorld::new();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
    medicine(&mut t.w, pc, 30, 0, 5, 20000);
    let st = &t.w.actor(pc).expect("pc").status;
    assert_eq!((st.hp_medicine, st.mp_medicine, st.sp_medicine), (30, 0, 5));
    assert!(additions::has(&t.w, pc, "Medicine1") && additions::has(&t.w, pc, "Medicine3"));
    assert!(!additions::has(&t.w, pc, "Medicine2"));
    assert_eq!(additions::get(&t.w, pc, "Medicine1").map(|b| b.core.lifetime_ms), Some(20000));
}
