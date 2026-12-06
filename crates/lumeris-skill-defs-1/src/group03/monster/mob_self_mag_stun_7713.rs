//! MobSelfMagStun: silences the targets around the caster.
//! Registered ids: 7713.

use lumeris_map_core::combat::additions::{self, concrete::silence};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each target within 100 of the caster that passes `check_valid_attack_target`: a Silence roll at
/// rate 30 → Silence for 2000 ms.
/// RNG: one `can_addition_apply_default` roll `rnd(0, 99)` per target, in area order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // intentional: the skill named as a stun applies Silence
    for act in area::targets(w, s, s, 100, false) {
        // one roll per target
        if can_addition_apply_default(w, s, act, DefaultAdditions::Silence, 30) {
            let b = silence(w, arg.skill.clone(), act, 2000);
            additions::apply(w, act, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC roll 29 < 30 applies, partner roll 30 does not.
    #[test]
    fn mob_self_mag_stun_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([29, 30]);
        cast(&mut fx, 7713, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99); 2]);
        assert_eq!(
            fx.trace(),
            [Tr::Area { center: MOB_POS, r: 100, n: 2 }, Tr::Apply { name: "Silence".into(), target: pc, life: 2000 }]
        );
        fx.check_clean("7713");
    }

    /// The skill applies Silence, not Stun, despite its name.
    #[test]
    fn mob_self_mag_stun_applies_silence() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([0, 0]);
        cast(&mut fx, 7713, mob, pc, 1);
        fx.rng_args();
        assert_eq!(adds(&fx, pc), ["Silence"]);
    }
}
