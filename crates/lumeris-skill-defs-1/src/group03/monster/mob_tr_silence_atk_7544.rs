//! MobTrSilenceAtk: silences the possessors of a PC target.
//! Registered ids: 7544.

use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::{self, Buff, concrete::silence};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_map_core::world::actors::possessed_actors;
use lumeris_skill::prelude::*;

/// Builds the addition applied to a possessor from `(skill, target, lifetime_ms)`.
pub(crate) type Ctor = fn(&mut World, Option<Skill>, ActorKey, i32) -> Buff;

/// Shared body of the nine possession-trap skills: if `d` is a PC, each of its possessors in slot order gets a
/// `can_addition_apply_default(which, rate)` roll, and on success the built addition (skill, act, life) is
/// applied; the PC itself and a mob target are untouched.
/// RNG: one `rnd(0, 99)` roll per possessor (none when the possessor resists 100 or is a boss).
// intentional: only possessors are affected, never the target PC
#[allow(clippy::too_many_arguments)]
pub(crate) fn tr_possessed(w: &mut World, s: ActorKey, d: ActorKey, arg: &SkillArg, which: DefaultAdditions, rate: i32, life: i32, ctor: Ctor) {
    if w.pc(d).is_err() {
        return;
    }
    for act in possessed_actors(w, d) {
        // one roll per possessor
        if can_addition_apply_default(w, s, act, which, rate) {
            let b = ctor(w, arg.skill.clone(), act, life);
            additions::apply(w, act, b);
        }
    }
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Silence at rate 20 for 30000 ms on each possessor of a PC target (`tr_possessed`).
/// RNG: one `rnd(0, 99)` addition roll per possessor.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    tr_possessed(w, s, d, arg, DefaultAdditions::Silence, 20, 30000, silence);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// One possessor: draw 19 < 20 silences it (30000 ms); the target PC itself is untouched.
    #[test]
    fn mob_tr_silence_atk_trace() {
        let mut fx = SkillFixture::new();
        let p = possessor(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([19]);
        cast(&mut fx, 7544, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Silence".into(), target: p, life: 30000 }]);
        assert!(adds(&fx, pc).is_empty());
        fx.check_clean("7544");
    }

    /// Draw 20 is not below 20; a mob target draws nothing.
    #[test]
    fn mob_tr_silence_atk_miss_and_mob_target() {
        let mut fx = SkillFixture::new();
        possessor(&mut fx);
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        fx.script([20]);
        cast(&mut fx, 7544, mob, pc, 1);
        fx.rng_args();
        assert!(fx.trace().is_empty());
        fx.script([]);
        cast(&mut fx, 7544, partner, mob, 1);
        assert!(fx.rng_args().is_empty());
    }
}
