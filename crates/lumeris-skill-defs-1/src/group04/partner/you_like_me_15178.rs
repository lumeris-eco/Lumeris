//! Partner skill 15178: knock-back and dark physical hit.
//! Registered ids: 15178.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `push_back(s, d, 6)`, then `physical_attack_1` on `d` with Dark, factor 1.1.
/// RNG: [`push_back` draws] → [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    push_back(w, s, d, 6);
    physical_attack_1(w, s, d, arg, Element::Dark, 1.1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    /// PC → mob: push back 6 cells, then one Dark physical hit of k 1.1.
    #[test]
    fn you_like_me_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS_PC_MOB);
        fcast!(fx, 15178, pc, mob, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [Tr::PushBack { n: 6 }, Tr::Phys { n: 1, element: Element::Dark as u8, atk_bonus: 1.1, def_type: 0, overload: 1 }]
        );
        fx.check_clean("15178");
    }
}
