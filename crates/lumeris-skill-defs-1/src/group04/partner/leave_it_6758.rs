//! Partner skill 6758: leave it, a knock-back and stun chance on enemies around the caster.
//! Registered ids: 6758.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, push_back};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid target within 200 of the caster; per target `push_back(s, t, 3)`, then
/// `can_addition_apply_default(Stun, 20)` → `stun(1000)`; then `physical_attack_2` (weapon element, 2.8).
/// RNG: per target [`push_back` draws] → `w.rnd(0, 99)`; then [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 200, false);
    for &act in &list {
        push_back(w, s, act, 3);
        // stun roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Stun, 20) {
            let b = stun(w, arg.skill.clone(), act, 1000);
            additions::apply(w, act, b);
        }
    }
    let e = welem(w, s);
    physical_attack_2(w, s, &list, arg, e, 2.8);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    /// The mob is pushed 3 cells, then draw 19 < 20 stuns it for 1000 ms.
    #[test]
    fn leave_it_trace() {
        let mut fx = SkillFixture::new();
        fx.script([19].into_iter().chain(PHYS_PC_MOB));
        fcast!(fx, 6758, pc, mob, 1);
        assert_eq!(fx.rng_args().first(), Some(&(0, 99)));
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: PC_POS, r: 200, n: 2 },
                Tr::PushBack { n: 3 },
                Tr::Apply { name: "Stun".into(), target: fx.mob, life: 1000 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 2.8, def_type: 0, overload: 2 },
            ]
        );
    }
}
