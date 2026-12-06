//! Partner skill 20048: dark world wind, a single dark physical hit.
//! Registered ids: 20048.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1(d, Dark, 1.3)`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    physical_attack_1(w, s, d, arg, Element::Dark, 1.3);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    #[test]
    fn dark_world_wind_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS_PC_MOB);
        fcast!(fx, 20048, pc, mob, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: Element::Dark as u8, atk_bonus: 1.3, def_type: 0, overload: 1 }]);
        fx.check_clean("20048");
    }
}
