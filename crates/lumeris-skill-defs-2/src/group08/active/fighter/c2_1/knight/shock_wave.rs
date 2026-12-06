//! Knight shock wave around the caster.
//! Registered ids: 2123.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within 200 of the caster takes one physical attack at `1.25+0.25*lv`.
/// RNG: [`physical_attack_2` draws per target].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let hit = area::targets(w, s, s, 200, false);
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &hit, arg, element, 1.25f32 + 0.25f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn shock_wave_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2123, pc, mob, 1);
        fx.rng_args();
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Area { r: 200, .. }));
        assert!(matches!(t[1], Tr::Phys { n: 1, atk_bonus, .. } if (atk_bonus - 1.5).abs() < 1e-6));
    }
}
