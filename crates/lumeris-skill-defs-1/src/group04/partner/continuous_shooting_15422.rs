//! Partner skill 15422: continuous shooting, five physical hits on one target.
//! Registered ids: 15422.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `arg_type` Attack, 5 hits on d, `delay_rate` 4.5, `physical_attack_2` (weapon element, 1.5).
/// RNG: [`physical_attack_2` draws] per hit.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.arg_type = SkillArgType::Attack;
    let target = [d; 5];
    arg.delay_rate = 4.5;
    let e = welem(w, s);
    physical_attack_2(w, s, &target, arg, e, 1.5);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PARTNER_MOB, fcast};

    /// Partner → mob: five hits on the same target in one attack.
    #[test]
    fn continuous_shooting_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS_PARTNER_MOB.repeat(5));
        let (_, arg) = fcast!(fx, 15422, partner, mob, 1);
        fx.rng_args();
        assert_eq!(arg.delay_rate, 4.5);
        assert_eq!(fx.trace(), [Tr::Phys { n: 5, element: Element::Neutral as u8, atk_bonus: 1.5, def_type: 0, overload: 2 }]);
        fx.check_clean("15422");
    }
}
