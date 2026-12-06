//! Bird pet strike.
//! Registered ids: 6503.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One physical attack with the weapon element at `2.7+0.3·lv`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 2.7f32 + 0.3f32 * f32::from(lv);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn pet_bird_atk_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        assert_eq!(fx.cast(entry(6503), fx.pc, fx.mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys_tr(1, 2.7f32 + 0.3f32, 1)]);
    }
}
