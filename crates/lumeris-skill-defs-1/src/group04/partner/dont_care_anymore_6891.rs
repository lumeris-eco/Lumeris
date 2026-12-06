//! Partner skill 6891: don't care anymore, a stun chance followed by a physical hit.
//! Registered ids: 6891.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `can_addition_apply_default(Stun, 40)` → `stun(3000)` on d (no attack-target check), then
/// `physical_attack_1(d, weapon element, 5.0)`. RNG: `w.rnd(0, 99)` → [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // stun roll
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stun, 40) {
        let b = stun(w, arg.skill.clone(), d, 3000);
        additions::apply(w, d, b);
    }
    let e = welem(w, s);
    physical_attack_1(w, s, d, arg, e, 5.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PARTNER_MOB, fcast};

    /// Draw 39 < 40 stuns the mob before the hit.
    #[test]
    fn dont_care_anymore_trace() {
        let mut fx = SkillFixture::new();
        fx.script([39].into_iter().chain(PHYS_PARTNER_MOB));
        fcast!(fx, 6891, partner, mob, 1);
        assert_eq!(fx.rng_args().first(), Some(&(0, 99)));
        assert_eq!(
            fx.trace(),
            [
                Tr::Apply { name: "Stun".into(), target: fx.mob, life: 3000 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 5.0, def_type: 0, overload: 1 },
            ]
        );
    }
}
