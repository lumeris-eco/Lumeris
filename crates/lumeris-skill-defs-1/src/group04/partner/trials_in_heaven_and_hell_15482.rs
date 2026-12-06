//! Partner skill 15482: area physical hit around the target.
//! Registered ids: 15482.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Valid attack targets within 200 of `d` (self included) take `physical_attack_2` with the weapon element, factor
/// 30.0. RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, d, 200, true);
    let e = welem(w, s);
    physical_attack_2(w, s, &list, arg, e, 30.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    /// PC → mob: the area around the mob holds the mob (valid) and the PC (not); one physical hit of k 30.0.
    #[test]
    fn trace_15482() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS_PC_MOB);
        fcast!(fx, 15482, pc, mob, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: MOB_POS, r: 200, n: 3 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 30.0, def_type: 0, overload: 2 },
            ]
        );
        fx.check_clean("15482");
    }
}
