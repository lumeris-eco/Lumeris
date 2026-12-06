//! Summon Death: summons a reaper next to the caster that casts its follow-up skill at the target.
//! Registered ids: 3324.

use std::any::Any;

use lumeris_map_core::combat::additions::{self, AdditionCore, BaseKind, Behavior, Buff, Class};
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::summon::delete_slave;
use lumeris_skill::mob_ai::cast::cast_skill;
use lumeris_skill::mob_ai::events;
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::at;

const MOB_ID: [u32; 6] = [0, 10250004, 10250005, 10250402, 10251001, 10251200];
const NEXT_SKILL: [u32; 6] = [0, 3325, 3326, 3327, 3328, 3329];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Spawns `MOB_ID[lv]` at the caster's cell plus a `(1, 10)` roll on x and another on y (move range 2500, master
/// `s`) and adds it to the caster's slaves; below lv 3 the caster gets a reaper buff (8000 ms, named "SumDeath"
/// plus a `(0, 99)` roll) that deletes the reaper at its end; the reaper casts `3324 + lv` at `d` (three times at
/// lv 1); then its AI starts. Random draws, in order: x, y, the buff name (lv < 3), then the mob's skill-use draws
/// per cast (`cast_skill`).
// a level above 5 or a failed spawn ends the skill there
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(id), Some(next)) = (at(&MOB_ID, lv), at(&NEXT_SKILL, lv)) else {
        return;
    };
    let Some((map, sx, sy)) = pos(w, s) else {
        return;
    };
    let x = sx.wrapping_add(i16::try_from(w.rnd(1, 10)).unwrap_or(0));
    let y = sy.wrapping_add(i16::try_from(w.rnd(1, 10)).unwrap_or(0));
    let Some(mob) = spawn_mob(w, map, id, x, y, 2500, Some(s)) else {
        return;
    };
    if let Ok(a) = w.actor_mut(s) {
        a.slaves.push(mob);
    }
    if lv < 3 {
        let name = format!("SumDeath{}", w.rnd(0, 99));
        let mut b = Buff::new(
            AdditionCore::new(name, BaseKind::Buff, arg.skill.clone(), 8000, 8000),
            Class::DefaultBuff,
        );
        b.beh.push(Box::new(Reaper { mob }));
        additions::apply(w, s, b);
    }
    let (target, tx, ty) = w.resolve(d).map_or((0, 0, 0), |a| (a.actor.actor_id.0, a.actor.x, a.actor.y));
    for _ in 0..if lv == 1 { 3 } else { 1 } {
        cast_skill(w, mob, next, lv, target, tx, ty);
    }
    // the follow-up skill may already have deleted the reaper; only a reaper still in the world starts its AI
    if w.resolve(mob).is_some() {
        events::start(w, mob);
    }
}

/// The reaper buff: the reaper is deleted when it ends.
struct Reaper {
    mob: ActorKey,
}

impl Behavior for Reaper {
    /// Removes the reaper from the caster's slaves, clears its task additions and deletes it (`delete_slave`).
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        delete_slave(w, a, self.mob);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1: the two position draws, then the spawn fails on the fixture (no mob data) and nothing more happens.
    #[test]
    fn sum_death_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([3, 7]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3324, 1, pc, mob), 0);
        assert_eq!(fx.rng_args(), [(1, 10), (1, 10)]);
        assert!(fx.trace().is_empty());
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.slaves.is_empty()));
    }

    /// lv 6 is outside the tables; nothing is drawn.
    #[test]
    fn sum_death_bad_level_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3324, 6, pc, mob);
        assert!(fx.rng_args().is_empty());
    }
}
