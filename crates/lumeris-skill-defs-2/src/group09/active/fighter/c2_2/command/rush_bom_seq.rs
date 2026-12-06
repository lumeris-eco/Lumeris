//! Command skill 2410: the single-target rush hit of 2409.
//! Registered ids: 2410.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::{at, weapon_element};

pub(crate) const FACTORS: [f32; 6] = [0.0, 0.25, 0.45, 0.65, 0.85, 1.05];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One physical attack on `d` with the weapon element at `FACTORS[lv]`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = at(&FACTORS, lv).unwrap_or(0.0);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn rush_bom_seq_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        assert_eq!(fx.cast(entry(2410), fx.pc, fx.mob, 3), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys_tr(1, 0.65, 1)]);
    }
}
