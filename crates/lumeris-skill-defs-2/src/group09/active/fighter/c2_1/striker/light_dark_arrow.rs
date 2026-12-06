//! Striker holy and dark arrows.
//! Registered ids: 2190, 2191.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_pc_bow_and_arrow, pc_arrow_down};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

/// `check_pc_bow_and_arrow` with one arrow.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _element: Element) -> i32 {
    check_pc_bow_and_arrow(w, s, 1)
}

/// Spends one arrow; `arg_type = Attack`; one physical attack with the skill's element at
/// `2.0+0.7·lv`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, element: Element) {
    pc_arrow_down(w, s, 1);
    let factor = 2.0f32 + 0.7f32 * f32::from(lv);
    arg.arg_type = SkillArgType::Attack;
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn light_dark_arrow_dark_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2191, 2, pc, mob);
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 2, Element::Dark));
        fx.rng_args();
        let k = 2.0f32 + 0.7f32 * 2.0;
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: Element::Dark as u8, atk_bonus: k, def_type: 0, overload: 1 }]);
        fx.check_clean("2191 lv2");
    }

    #[test]
    fn light_dark_arrow_try_cast_needs_a_bow() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2190), fx.pc, fx.mob, 1), -5);
    }
}
