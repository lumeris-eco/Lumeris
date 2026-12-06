//! Bounty Hunter skill 2179: a neutral slash that ignores the right-hand defence.
//! Registered ids: 2179.

use lumeris_map_core::combat::damage::{DefType, physical_attack_4};
use lumeris_skill::prelude::*;

use super::slash;

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// One physical attack on `d` with `DefType::IgnoreRight`, neutral element, factor `1.0+0.5*lv`.
/// RNG: [`physical_attack_4` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.5f32 * f32::from(lv);
    physical_attack_4(w, s, &[d], arg, DefType::IgnoreRight, Element::Neutral, 0, factor, false);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn edged_slash_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        assert_eq!(fx.cast(entry(2179), fx.pc, fx.mob, 2), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 2.0, def_type: 4, overload: 4 }]);
    }

    #[test]
    fn edged_slash_try_cast_needs_an_enemy() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2179), fx.pc, fx.pc, 1), -14);
    }
}
