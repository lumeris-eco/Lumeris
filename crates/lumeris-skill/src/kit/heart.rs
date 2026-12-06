//! The H.E.ART skill base: the H.E.ART skills 10101-10109
//! open a co-op orb session at cast start and fire with the orb level at the end, paying engage points only when at
//! least one supporter joined. RNG: none in the base.

use lumeris_db::ids::ActorKey;
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::hooks::SKILL_CANNOT_USE;
use lumeris_map_core::timed::managers::EngagePoint;
use lumeris_map_core::world::World;

/// The skill's fire body: `(caster, target, args, skill level, orb level)`.
pub type FireFn = fn(&mut World, ActorKey, ActorKey, &mut SkillArg, u8, i32);

/// Cast check: -14 (fail byte 0xF2) without `ep_cost` engage points; else
/// the session of this caster is (re)opened for the cast time, 5000 ms when the skill has none.
pub fn try_cast(w: &mut World, pc: ActorKey, arg: &SkillArg, ep_cost: i32) -> i32 {
    let Ok(p) = w.pc(pc) else { return SKILL_CANNOT_USE };
    if !EngagePoint::is_enough(p, ep_cost) {
        return -14;
    }
    // a missing `arg.skill` fails the cast
    let Some(skill) = &arg.skill else { return SKILL_CANNOT_USE };
    let charge_ms = if skill.data.cast_time > 0 { skill.data.cast_time } else { 5000 };
    // the heart session expiry uses the local wall clock, like the other timed managers
    w.heart_open(pc, skill.id(), charge_ms, lumeris_map_core::quest::quest::now());
    0
}

/// Skill body: non-PC casters and sessions without an orb do nothing (EP
/// untouched); otherwise the EP are spent and `fire` runs with the orb level.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, ep_cost: i32, fire: FireFn) {
    if w.pc(s).is_err() {
        return;
    }
    let orbs = w.heart_close(s).map_or(0, |h| h.level);
    if orbs < 1 {
        return;
    }
    if let Ok(p) = w.pc_mut(s) {
        EngagePoint::spend(p, ep_cost);
    }
    fire(w, s, d, arg, lv, orbs);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};

    use super::*;

    fn fire(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, orbs: i32) {
        arg.hp.push(orbs);
        let _ = w.pc(s);
    }

    fn ep(w: &World, pc: ActorKey) -> i32 {
        w.pc(pc).map_or(-1, EngagePoint::current)
    }

    #[test]
    fn heart_cycle() {
        let mut t = TestWorld::new();
        t.w.rng_test = lumeris_map_core::world::rng::RngTest::strict([]);
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        let (_, helper) = t.add_pc(FIXTURE_MAP, 10150, 10050);
        let mut arg = SkillArg { skill: Some(lumeris_db::skill::Skill::default()), ..SkillArg::default() };
        assert_eq!(try_cast(&mut t.w, pc, &arg, 30), -14, "no EP");
        if let Ok(p) = t.w.pc_mut(pc) {
            lumeris_map_core::timed::managers::engage_point_set(p, 30);
        }
        assert_eq!(try_cast(&mut t.w, pc, &SkillArg::default(), 30), SKILL_CANNOT_USE);
        // no supporter: fails silently, EP untouched
        assert_eq!(try_cast(&mut t.w, pc, &arg, 30), 0);
        proc(&mut t.w, pc, pc, &mut arg, 1, 30, fire);
        assert_eq!((ep(&t.w, pc), arg.hp.len()), (30, 0));
        // one supporter: one orb, EP spent
        assert_eq!(try_cast(&mut t.w, pc, &arg, 30), 0);
        assert_eq!(t.w.heart_accept(pc, helper, lumeris_map_core::quest::quest::now()), 1);
        proc(&mut t.w, pc, pc, &mut arg, 1, 30, fire);
        assert_eq!((ep(&t.w, pc), arg.hp.clone()), (0, vec![1]));
        assert!(t.w.rng_test.log.is_empty());
    }
}
