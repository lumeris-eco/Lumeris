//! Dog pet area attack.
//! Registered ids: 6309.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One physical attack with the weapon element at `1.0+0.2·lv` on each valid attack target within 200 of the caster.
/// RNG: [`physical_attack_2` draws per target].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.2f32 * f32::from(lv);
    let list = area::targets(w, s, s, 200, false);
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn pet_dog_atk_circle_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        assert_eq!(fx.cast(entry(6309), fx.pc, fx.mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Area { center: PC_POS, r: 200, n: 2 }, phys_tr(1, 1.0f32 + 0.2f32, 2)]);
    }
}
