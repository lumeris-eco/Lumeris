//! MobPerfectcritical: one defence-ignoring hit on the target.
//! Registered ids: 7558.

use lumeris_map_core::combat::damage::{DefType, physical_attack_4};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One `physical_attack` on `d`: `DefType::IgnoreAll`, Neutral, index 0, k 1.0, last flag false.
/// RNG: the `physical_attack` draws.
// intentional: nothing forces a critical despite the skill name
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    physical_attack_4(w, s, &[d], arg, DefType::IgnoreAll, Element::Neutral, 0, 1.0f32, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn mob_perfectcritical_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script(PHYS);
        cast(&mut fx, 7558, mob, pc, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace()[0],
            Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 1.0, def_type: DefType::IgnoreAll as u8, overload: 4 }
        );
        fx.check_clean("7558");
    }
}
