//! Partner skill 6919: area stun and physical hit around the target.
//! Registered ids: 6919.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Valid attack targets within 100 of `d` (`area::targets`, self included) each get
/// `can_addition_apply_default(Stun, 40)` → `stun(2000)`; then `physical_attack_2` with the weapon element, factor
/// 10.0. RNG: per target one `rnd(0, 99)` → [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, d, 100, true);
    for &act in &list {
        if can_addition_apply_default(w, s, act, DefaultAdditions::Stun, 40) {
            let b = stun(w, arg.skill.clone(), act, 2000);
            additions::apply(w, act, b);
        }
    }
    let e = welem(w, s);
    physical_attack_2(w, s, &list, arg, e, 10.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    #[test]
    fn please_take_care_of_me_trace() {
        let mut fx = SkillFixture::new();
        fx.script([39].into_iter().chain(PHYS_PC_MOB));
        fcast!(fx, 6919, pc, mob, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: MOB_POS, r: 100, n: 3 },
                Tr::Apply { name: "Stun".into(), target: fx.mob, life: 2000 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 10.0, def_type: 0, overload: 2 },
            ]
        );
    }
}
