//! Monster skill 7898: zillion blade, a physical area attack around the target.
//! Registered ids: 7987.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group04::partner::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid target within 100 of d (d included), `physical_attack_2` (weapon element, 25.0).
/// RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, d, 100, true);
    let e = welem(w, s);
    physical_attack_2(w, s, &list, arg, e, 25.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    /// PC → mob: the area around the mob holds the mob (valid) and the PC (not); one physical hit of k 25.0.
    #[test]
    fn trace_7987() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS_PC_MOB);
        fcast!(fx, 7987, pc, mob, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: MOB_POS, r: 100, n: 3 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 25.0, def_type: 0, overload: 2 },
            ]
        );
        fx.check_clean("7987");
    }
}
