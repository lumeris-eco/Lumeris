//! VolcanoHall: a Neutral blast on each target around the caster.
//! Registered ids: 7821.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each target within 300 of the caster that passes `check_valid_attack_target`, one single-target
/// `magic_attack` Neutral with k 5.0. RNG: the `magic_attack` draws per target in order.
// intentional: each single-target call resets `affected_actors`, so only the last target shows in the SKILL
// packet the client gets
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in area::targets(w, s, s, 300, false) {
        magic_attack_1(w, s, act, arg, Element::Neutral, 5.0f32);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn volcano_hall_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG; 2]);
        cast(&mut fx, 7821, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0); 2]);
        let magic: Vec<_> = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Remove { .. })).collect();
        let one = Tr::Magic { n: 1, element: Element::Neutral as u8, k: 5.0 };
        assert_eq!(magic, [Tr::Area { center: MOB_POS, r: 300, n: 2 }, one.clone(), one]);
        fx.check_clean("7821");
    }

    /// Each single-target `magic_attack` resets `affected_actors`, so only the last target is shown.
    #[test]
    fn volcano_hall_shows_only_last_target() {
        let mut fx = SkillFixture::new();
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        fx.script([MAG; 2]);
        let arg = cast(&mut fx, 7821, mob, pc, 1);
        fx.rng_args();
        assert_eq!(arg.affected_actors, [partner]);
    }
}
