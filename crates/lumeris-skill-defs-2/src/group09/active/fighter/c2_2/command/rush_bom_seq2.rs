//! Command skill 2411: the area blast of 2409.
//! Registered ids: 2411.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::rush_bom_seq::FACTORS;
use crate::group09::active::fighter::c2_2::bountyhunter::slash::{at, weapon_element};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One physical attack over the valid targets within 150 of the caster, weapon element, `FACTORS[lv]` (shared with
/// 2410). RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = at(&FACTORS, lv).unwrap_or(0.0);
    let list = area::targets(w, s, s, 150, false);
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn rush_bom_seq2_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        assert_eq!(fx.cast(entry(2411), fx.pc, fx.mob, 5), 0);
        fx.rng_args();
        assert_eq!(fx.trace().last(), Some(&phys_tr(1, 1.05, 2)));
    }
}
