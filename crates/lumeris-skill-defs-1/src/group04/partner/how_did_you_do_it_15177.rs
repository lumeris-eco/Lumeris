//! Partner skill 15177: how did you do it, a stun chance and physical hit on enemies around the caster.
//! Registered ids: 15177.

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

/// Every valid target within 200 of the caster; per target `can_addition_apply_default(Stun, 40)` →
/// `stun(2500)`; then `physical_attack_2` (weapon element, 2.5).
/// RNG: per target `w.rnd(0, 99)` → [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 200, false);
    for &act in &list {
        // stun roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Stun, 40) {
            let b = stun(w, arg.skill.clone(), act, 2500);
            additions::apply(w, act, b);
        }
    }
    let e = welem(w, s);
    physical_attack_2(w, s, &list, arg, e, 2.5);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    /// PC caster: the mob (100 away) and the partner are in range, only the mob is valid; draw 39 < 40 stuns.
    #[test]
    fn how_did_you_do_it_trace() {
        let mut fx = SkillFixture::new();
        fx.script([39].into_iter().chain(PHYS_PC_MOB));
        fcast!(fx, 15177, pc, mob, 1);
        assert_eq!(fx.rng_args().first(), Some(&(0, 99)));
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: PC_POS, r: 200, n: 2 },
                Tr::Apply { name: "Stun".into(), target: fx.mob, life: 2500 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 2.5, def_type: 0, overload: 2 },
            ]
        );
        fx.check_clean("15177");
    }
}
