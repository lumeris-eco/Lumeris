//! Command skill 2378: the blast of the bomb planted by 2362.
//! Registered ids: 2378.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One physical attack over the valid targets within 150 of `d`, each listed twice, weapon element, `0.5+0.5*lv`.
/// RNG: [`physical_attack_2` draws] per list entry.
// intentional: every target is listed twice, so each victim takes two hits on the client.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 0.5f32 + 0.5f32 * f32::from(lv);
    let list: Vec<_> = area::targets(w, s, d, 150, false).into_iter().flat_map(|a| [a, a]).collect();
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// Cast on the caster itself (the area around `d` excludes `d`): the mob next to it is hit twice.
    #[test]
    fn set_bomb2_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().repeat(2));
        assert_eq!(fx.cast(entry(2378), fx.pc, fx.pc, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace().last(), Some(&Tr::Phys { n: 2, element: 0, atk_bonus: 1.0, def_type: 0, overload: 2 }));
    }
}
