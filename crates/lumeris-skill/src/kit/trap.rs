//! The trap skill base: an `ActorSkill` with a skill event handler whose actor-move event fires the skill's
//! `proc_skill` for every valid mover within the trap's sight range, and a ticker (first tick at 0, period 1000 ms)
//! that counts the lifetime down and deletes the trap. The trap state lives in the world's `skill_ext` keyed by the
//! trap actor, because the move event reaches the trap actor, not the task. RNG (base): none; per trigger the skill
//! draws (physical attack, then `can_addition_apply`, then `push_back`).

use std::collections::HashMap;

use lumeris_db::ids::ActorKey;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::Buff;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, count_item, take_item};
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::{HandlerKind, World};

use crate::kit::{Ticker, area, ground};

/// A trap skill's trigger body: caster, mover, trap actor, the
/// trap's arg clone, level, factor.
pub type ProcSkillFn = fn(&mut World, ActorKey, ActorKey, ActorKey, &mut SkillArg, u8, f32);

/// Where the trap sits: on the caster or on the cast cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PosType {
    SActor,
    Args,
}

/// One trap skill: its fixed settings and the lifetime and range it computes for this cast.
// Lifetime, range and factor are per-cast values, never shared between casts.
#[derive(Debug, Clone, Copy)]
pub struct TrapDef {
    pub one_times: bool,
    pub range: u32,
    pub pos: PosType,
    pub lifetime: i32,
    pub proc_skill: ProcSkillFn,
}

pub(crate) struct TrapState {
    s: ActorKey,
    arg: SkillArg,
    level: u8,
    one_times: bool,
    factor: f32,
    proc_skill: ProcSkillFn,
    task: Option<TaskId>,
    lifetime: i32,
}

/// The kit's part of the world's `skill_ext`, held inside the mob AI's ext so both share the one slot.
#[derive(Default)]
pub(crate) struct KitExt {
    traps: HashMap<u32, TrapState>,
}

fn traps(w: &mut World) -> Option<&mut HashMap<u32, TrapState>> {
    crate::mob_ai::runner::ext_mut(w).map(|e| &mut e.kit.traps)
}

const TRAP_ITEM: u32 = 10021900;
const PERIOD_MS: i32 = 1000;

/// Cast check: takes one trap item when the PC has one; returns 0 either way.
// intentional: the item is taken but not required
pub fn try_cast(w: &mut World, pc: ActorKey) -> i32 {
    if count_item(w, pc, TRAP_ITEM) > 0 {
        take_item(w, pc, TRAP_ITEM, 1);
    }
    0
}

/// Skill body, after the trap skill filled `def` for this cast. Returns the trap actor.
pub fn proc(w: &mut World, s: ActorKey, arg: &SkillArg, level: u8, def: &TrapDef) -> Option<ActorKey> {
    let factor = trap_dam_up_level(w, s).map_or(1.0f32, |lv| 1.10f32 + 0.02f32 * f32::from(lv));
    // no trap without `arg.skill`
    let skill = arg.skill.clone()?;
    let map_id = w.resolve(s)?.actor.map_id;
    let (x, y) = match def.pos {
        PosType::SActor => w.resolve(s).map(|a| (a.actor.x, a.actor.y))?,
        PosType::Args => area::ground(w, s, arg)?,
    };
    // checked before placing: a trap without state would stay on the map forever
    traps(w)?;
    let trap = ground::place(w, skill, s, map_id, x, y, HandlerKind::Skill, def.range)?;
    let st = TrapState {
        s,
        arg: arg.partial_clone(),
        level,
        one_times: def.one_times,
        factor,
        proc_skill: def.proc_skill,
        task: None,
        lifetime: def.lifetime,
    };
    if let Some(t) = traps(w) {
        t.insert(trap.generation, st);
    }
    let task = Ticker::new("Trap", trap, tick).start(w, 0, PERIOD_MS);
    if let Some(st) = traps(w).and_then(|t| t.get_mut(&trap.generation)) {
        st.task = Some(task);
    }
    Some(trap)
}

/// The skill level of the caster's `TrapDamUp` passive, when it has one.
fn trap_dam_up_level(w: &World, s: ActorKey) -> Option<u8> {
    let a = w.resolve(s)?.actor.status.additions.get("TrapDamUp")?;
    Some(a.as_any().downcast_ref::<Buff>()?.core.skill.as_ref()?.level)
}

/// One lifetime tick: counts the lifetime down by the period and deletes the trap when it ran out.
fn tick(w: &mut World, trap: &mut ActorKey, me: TaskId) -> HResult {
    let Some(st) = traps(w).and_then(|t| t.get_mut(&trap.generation)) else {
        w.deactivate_task(me);
        return Ok(());
    };
    if st.lifetime > 0 {
        st.lifetime -= PERIOD_MS;
    } else {
        w.deactivate_task(me);
        remove(w, *trap);
    }
    Ok(())
}

/// The trap's move event, raised by the skill event handler for a RUN move start of `mover` seen by the trap actor.
/// A move caused by `proc_skill` itself (`push_back`) re-enters here;
/// the nested call works on its own copy of the arg and the last writer keeps it.
pub fn on_actor_move(w: &mut World, trap: ActorKey, mover: ActorKey) {
    let Some(st) = traps(w).and_then(|t| t.get(&trap.generation)) else { return };
    let (s, level, factor, one_times, proc_skill, task) = (st.s, st.level, st.factor, st.one_times, st.proc_skill, st.task);
    let mut arg = st.arg.clone();
    if !check_valid_attack_target(w, s, mover) {
        return;
    }
    proc_skill(w, s, mover, trap, &mut arg, level, factor);
    ground::send_skill(w, trap, &arg, false);
    if let Some(st) = traps(w).and_then(|t| t.get_mut(&trap.generation)) {
        st.arg = arg;
    }
    if one_times {
        if let Some(task) = task {
            w.deactivate_task(task);
        }
        remove(w, trap);
    }
}

/// True while `trap` is a live trap (its actor and its state exist).
pub fn is_trap(w: &mut World, trap: ActorKey) -> bool {
    w.resolve(trap).is_some() && traps(w).is_some_and(|t| t.contains_key(&trap.generation))
}

fn remove(w: &mut World, trap: ActorKey) {
    if let Some(t) = traps(w) {
        t.remove(&trap.generation);
    }
    ground::remove(w, trap);
}

#[cfg(test)]
mod tests {
    use lumeris_db::skill::Skill;
    use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};

    use super::*;

    fn pit(w: &mut World, s: ActorKey, m: ActorKey, _t: ActorKey, arg: &mut SkillArg, lv: u8, _f: f32) {
        // PitTrap's `can_addition_apply(SlowFoot, 30 + 10 * lv)`: one `rnd(0, 99)`
        let _ = (s, lv, w.rnd(0, 99));
        arg.affected_actors.push(m);
    }

    fn def(one_times: bool, lifetime: i32) -> TrapDef {
        TrapDef { one_times, range: 100, pos: PosType::SActor, lifetime, proc_skill: pit }
    }

    fn cast_arg() -> SkillArg {
        SkillArg { skill: Some(Skill::default()), ..SkillArg::default() }
    }

    #[tokio::test(start_paused = true)]
    async fn trap_lives_for_its_lifetime() {
        let mut t = TestWorld::new();
        t.w.rng_test = lumeris_map_core::world::rng::RngTest::strict([]);
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        let trap = proc(&mut t.w, pc, &cast_arg(), 1, &def(true, 3000)).expect("placed");
        let a = t.w.actor(trap).expect("live");
        assert_eq!((a.x, a.y, a.sight_range, a.invisible), (10050, 10050, 100, false));
        assert_eq!(t.w.resolve(trap).map(|m| m.rt.handler), Some(HandlerKind::Skill));
        // ticks at 0, 1000, 2000 count 3000 down; the tick at 3000 deletes
        t.advance(2999).await;
        assert!(is_trap(&mut t.w, trap));
        t.advance(1).await;
        assert!(!is_trap(&mut t.w, trap));
        assert!(t.w.resolve(trap).is_none());
        assert!(t.w.rng_test.log.is_empty());
    }

    #[test]
    fn args_position_and_missing_skill() {
        let mut t = TestWorld::new();
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        let mut d = def(false, 1000);
        d.pos = PosType::Args;
        let arg = SkillArg { x: 128, y: 128, ..cast_arg() };
        let trap = proc(&mut t.w, pc, &arg, 1, &d).expect("placed");
        assert_eq!(t.w.actor(trap).map(|a| (a.x, a.y)), Ok((50, -50)));
        assert!(proc(&mut t.w, pc, &SkillArg::default(), 1, &d).is_none());
    }

    #[test]
    fn one_time_trap_fires_once_with_one_draw() {
        let mut t = TestWorld::new();
        t.w.rng_test = lumeris_map_core::world::rng::RngTest::strict([42]);
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        let mob = crate::kit::area::tests::mob_at(&mut t.w, 10050, 10150);
        let trap = proc(&mut t.w, pc, &cast_arg(), 1, &def(true, 10000)).expect("placed");
        on_actor_move(&mut t.w, trap, mob);
        assert_eq!(t.w.rng_test.args(), [(0, 99)]);
        assert!(!is_trap(&mut t.w, trap));
        on_actor_move(&mut t.w, trap, mob);
        assert_eq!(t.w.rng_test.args().len(), 1);
    }

    /// The move event reaches the trap through core and the installed hooks, and only for a RUN start.
    #[test]
    fn routed_run_start_fires_walk_does_not() {
        lumeris_map_core::hooks::install(crate::hooks_impl::HOOKS);
        let mut t = TestWorld::new();
        t.w.rng_test = lumeris_map_core::world::rng::RngTest::strict([42]);
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        let mob = crate::kit::area::tests::mob_at(&mut t.w, 10050, 10150);
        let trap = proc(&mut t.w, pc, &cast_arg(), 1, &def(true, 10000)).expect("placed");
        use lumeris_map_core::events::{MoveType, on_actor_starts_moving};
        on_actor_starts_moving(&mut t.w, trap, mob, [10050, 10150, 0], 0, 400, MoveType::WALK);
        assert!(is_trap(&mut t.w, trap));
        on_actor_starts_moving(&mut t.w, trap, mob, [10050, 10150, 0], 0, 400, MoveType::RUN);
        assert_eq!(t.w.rng_test.args(), [(0, 99)]);
        assert!(!is_trap(&mut t.w, trap));
    }

    #[test]
    fn invalid_mover_does_not_fire() {
        let mut t = TestWorld::new();
        t.w.rng_test = lumeris_map_core::world::rng::RngTest::strict([]);
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        let trap = proc(&mut t.w, pc, &cast_arg(), 1, &def(true, 10000)).expect("placed");
        // the caster is never a valid target of itself (attack-target check with d == s)
        on_actor_move(&mut t.w, trap, pc);
        assert!(is_trap(&mut t.w, trap));
        assert!(t.w.rng_test.log.is_empty());
    }

    #[test]
    fn trap_dam_up_sets_the_factor() {
        let mut t = TestWorld::new();
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        let factor = |w: &mut World, k: ActorKey| traps(w).and_then(|t| t.get(&k.generation)).map(|s| s.factor);
        let trap = proc(&mut t.w, pc, &cast_arg(), 1, &def(true, 1000)).expect("placed");
        assert_eq!(factor(&mut t.w, trap), Some(1.0));
        let sk = Skill { level: 3, ..Skill::default() };
        let core = lumeris_map_core::combat::additions::AdditionCore::new(
            "TrapDamUp",
            lumeris_map_core::combat::additions::BaseKind::Passive,
            Some(sk),
            0,
            i32::MAX,
        );
        let buff = Buff::new(core, lumeris_map_core::combat::additions::Class::Passive);
        if let Ok(a) = t.w.actor_mut(pc) {
            a.status.additions.insert("TrapDamUp".into(), Box::new(buff));
        }
        let trap = proc(&mut t.w, pc, &cast_arg(), 1, &def(true, 1000)).expect("placed");
        // 1.10 + 0.02 * TrapDamUp level 3, in f32
        assert_eq!(factor(&mut t.w, trap), Some(1.10f32 + 0.02f32 * 3.0));
    }

    #[test]
    fn foreign_skill_ext_places_no_trap() {
        let mut t = TestWorld::new();
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        t.w.skill_ext = Some(Box::new(0u8));
        let n = t.w.actors.len();
        assert!(proc(&mut t.w, pc, &cast_arg(), 1, &def(true, 1000)).is_none());
        assert_eq!(t.w.actors.len(), n, "nothing left on the map");
    }

    #[test]
    fn try_cast_is_always_zero() {
        let mut t = TestWorld::new();
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        assert_eq!(try_cast(&mut t.w, pc), 0);
    }
}
