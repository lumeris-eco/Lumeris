//! Partner skill 6873: area stun and physical hit around the caster.
//! Registered ids: 6873.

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

/// Valid attack targets within 150 of the caster (`area::targets`, self excluded) each get
/// `can_addition_apply_default(Stun, 40)` → `stun(2000)`; then `physical_attack_2` with the weapon element, factor
/// 6.0. RNG: per target one `rnd(0, 99)` → [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 150, false);
    for &act in &list {
        if can_addition_apply_default(w, s, act, DefaultAdditions::Stun, 40) {
            let b = stun(w, arg.skill.clone(), act, 2000);
            additions::apply(w, act, b);
        }
    }
    let e = welem(w, s);
    physical_attack_2(w, s, &list, arg, e, 6.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    /// Draw 40 is not below 40: no Stun, the physical hit still lands.
    #[test]
    fn shin_storm_sword_trace() {
        let mut fx = SkillFixture::new();
        fx.script([40].into_iter().chain(PHYS_PC_MOB));
        fcast!(fx, 6873, pc, mob, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: PC_POS, r: 150, n: 2 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 6.0, def_type: 0, overload: 2 },
            ]
        );
    }
}
