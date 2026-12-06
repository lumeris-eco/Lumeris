//! Partner skill 15173: like a pie, a knock-back followed by a physical hit.
//! Registered ids: 15173.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `push_back(s, d, 6)`, then `physical_attack_1(d, weapon element, 1.0)`.
/// RNG: [`push_back` draws] → [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    push_back(w, s, d, 6);
    let e = welem(w, s);
    physical_attack_1(w, s, d, arg, e, 1.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    /// PC → mob: push back 6 cells, then one physical hit of k 1.0.
    #[test]
    fn like_a_pie_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS_PC_MOB);
        fcast!(fx, 15173, pc, mob, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [Tr::PushBack { n: 6 }, Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 1.0, def_type: 0, overload: 1 }]
        );
        fx.check_clean("15173");
    }
}
