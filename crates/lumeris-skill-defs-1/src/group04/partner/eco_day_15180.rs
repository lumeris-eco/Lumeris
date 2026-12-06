//! Partner skill 15180: eco day, a physical hit with a large critical bonus.
//! Registered ids: 15180.

use lumeris_map_core::combat::damage::{DefType, physical_attack_6};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_6([d], Def, weapon element, 0, 3.0, false, 0, false, 0, 100)` (+100 critical rate).
/// RNG: [`physical_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let e = welem(w, s);
    physical_attack_6(w, s, &[d], arg, DefType::Def, e, 0, 3.0, false, 0.0, false, 0, 100);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    #[test]
    fn eco_day_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS_PC_MOB);
        fcast!(fx, 15180, pc, mob, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 3.0, def_type: 0, overload: 6 }]);
        fx.check_clean("15180");
    }
}
