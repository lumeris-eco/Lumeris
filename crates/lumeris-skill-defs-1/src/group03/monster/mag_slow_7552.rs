//! Monster skill 7552: a magic hit that may slow.
//! Registered ids: 7552.

use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A roll at 20 against `CannotMove` applies `move_speed_down(60000)`, then `magic_attack_1(s, d, Neutral, 0.8)`.
/// RNG: the slow roll (`rnd(0, 99)`), then [`magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // intentional: rolled against `CannotMove`, but the applied addition is `move_speed_down`
    // slow roll
    if can_addition_apply_default(w, s, d, DefaultAdditions::CannotMove, 20) {
        let b = move_speed_down(w, arg.skill.clone(), d, 60000);
        additions::apply(w, d, b);
    }
    magic_attack_1(w, s, d, arg, Element::Neutral, 0.8f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Draw 19 < 20: MoveSpeedDown (60000 ms) before the magic attack.
    #[test]
    fn mag_slow_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([19, MAG, 3500]);
        cast(&mut fx, 7552, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99), (0, 0), (0, 3500)]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Apply { name: "MoveSpeedDown".into(), target: pc, life: 60000 }, Tr::Magic { n: 1, element: Element::Neutral as u8, k: 0.8 }]
        );
        fx.check_clean("7552");
    }

    /// The applied addition is MoveSpeedDown.
    #[test]
    fn mag_slow_applies_movespeeddown() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([0, MAG, 3500]);
        cast(&mut fx, 7552, mob, pc, 1);
        fx.rng_args();
        assert_eq!(adds(&fx, pc), ["MoveSpeedDown"]);
    }
}
