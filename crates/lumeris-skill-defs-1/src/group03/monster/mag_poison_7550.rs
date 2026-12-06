//! Monster skill 7550: a magic hit that may poison.
//! Registered ids: 7550.

use lumeris_map_core::combat::additions::{self, concrete::poison};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A poison roll at 20 applies `poison(30000)`, then `magic_attack_1(s, d, Neutral, 0.8)`.
/// RNG: the poison roll (`rnd(0, 99)`), then [`magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // poison roll
    if can_addition_apply_default(w, s, d, DefaultAdditions::Poison, 20) {
        let b = poison(w, arg.skill.clone(), d, 30000);
        additions::apply(w, d, b);
    }
    magic_attack_1(w, s, d, arg, Element::Neutral, 0.8f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Draw 19 < 20: Poison (30000 ms) before the magic attack.
    #[test]
    fn mag_poison_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([19, MAG, 3500]);
        cast(&mut fx, 7550, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99), (0, 0), (0, 3500)]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Apply { name: "Poison".into(), target: pc, life: 30000 }, Tr::Magic { n: 1, element: Element::Neutral as u8, k: 0.8 }]
        );
        fx.check_clean("7550");
    }

    /// The applied addition is Poison.
    #[test]
    fn mag_poison_applies_poison() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([0, MAG, 3500]);
        cast(&mut fx, 7550, mob, pc, 1);
        fx.rng_args();
        assert_eq!(adds(&fx, pc), ["Poison"]);
    }
}
