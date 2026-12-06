//! The reaper's level-4 follow-up of Summon Death: confusion and neutral magic around the target, then the reaper
//! vanishes.
//! Registered ids: 3328.

use lumeris_map_core::combat::additions::{self, concrete::confuse};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::sum_death4::vanish;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Each valid attack target within 200 of `d` rolls `Confuse` at 50 and on success is confused for 1000 ms; then
/// they all take neutral magic, factor 6.0; a mob caster vanishes. Random draws: one confuse roll per target, then
/// those of `magic_attack_6`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, d, 200, true);
    for &a in &list {
        if can_addition_apply_default(w, s, a, DefaultAdditions::Confuse, 50) {
            let b = confuse(w, arg.skill.clone(), a, 1000);
            additions::apply(w, a, b);
        }
    }
    magic_attack_6(w, s, &list, arg, Element::Neutral, 6.0);
    vanish(w, s);
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// PC caster at the mob: a confuse roll of 49 confuses it for 1000 ms, then neutral magic (6.0).
    #[test]
    fn sum_death5_trace() {
        let mut fx = SkillFixture::new();
        let mut s = vec![49];
        s.extend(mag1());
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3328, 1, pc, mob);
        let t = fx.trace();
        assert_eq!(t[1], apply("Confuse", mob, 1000));
        assert!(t.contains(&magic(1, Element::Neutral, 6.0)));
        assert_eq!(fx.rng_args()[0], (0, 99));
    }
}
