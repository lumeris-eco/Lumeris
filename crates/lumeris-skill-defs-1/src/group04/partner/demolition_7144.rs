//! Partner skill 7144: demolition, a single heavy physical hit.
//! Registered ids: 7144.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1(d, weapon element, 18.0)`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let e = welem(w, s);
    physical_attack_1(w, s, d, arg, e, 18.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PARTNER_MOB, fcast};

    /// Partner → mob (no weapon-wear draw for a partner).
    #[test]
    fn demolition_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS_PARTNER_MOB);
        fcast!(fx, 7144, partner, mob, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 18.0, def_type: 0, overload: 1 }]);
        fx.check_clean("7144");
    }
}
