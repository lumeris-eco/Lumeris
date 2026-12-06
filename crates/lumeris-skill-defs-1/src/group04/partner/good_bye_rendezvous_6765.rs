//! Partner skill 6765: good-bye rendezvous, a neutral magic burst with five status chances.
//! Registered ids: 6765.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{DefaultAdditions as D, can_addition_apply_default, check_valid_attack_target};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::is_boss;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid target within 300 of the caster, `magic_attack_6(Neutral, 2.0)`; per target (not boss, not self,
/// still valid) five 50 % statuses of 4000 ms.
/// RNG: [`magic_attack_6` draws] → per target one `w.rnd(0, 99)` each for Stun, SlowFoot, Silence, CannotMove and
/// Confuse, in that order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 300, false);
    magic_attack_6(w, s, &list, arg, Element::Neutral, 2.0);
    let sk = arg.skill.clone();
    for act in list {
        if is_boss(w, act) || act == s || !check_valid_attack_target(w, s, act) {
            continue;
        }
        // stun roll
        if can_addition_apply_default(w, s, act, D::Stun, 50) {
            let b = concrete::stun(w, sk.clone(), act, 4000);
            additions::apply(w, act, b);
        }
        // slow-foot roll
        if can_addition_apply_default(w, s, act, D::SlowFoot, 50) {
            let b = concrete::move_speed_down(w, sk.clone(), act, 4000);
            additions::apply(w, act, b);
        }
        // silence roll
        if can_addition_apply_default(w, s, act, D::Silence, 50) {
            let b = concrete::silence(w, sk.clone(), act, 4000);
            additions::apply(w, act, b);
        }
        // cannot-move roll
        if can_addition_apply_default(w, s, act, D::CannotMove, 50) {
            let b = concrete::cannot_move(sk.clone(), 4000);
            additions::apply(w, act, b);
        }
        // confuse roll
        if can_addition_apply_default(w, s, act, D::Confuse, 50) {
            let b = concrete::confuse(w, sk.clone(), act, 4000);
            additions::apply(w, act, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PARTNER_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, relement};

    /// Partner caster: the mob is hit, then draws 49/50/49/50/49 apply Stun, Silence, Confuse.
    #[test]
    fn good_bye_rendezvous_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 49, 50, 49, 50, 49]);
        fcast!(fx, 6765, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 99), (0, 99), (0, 99), (0, 99), (0, 99)]);
        let mob = fx.mob;
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: PARTNER_POS, r: 300, n: 2 },
                Tr::Magic { n: 1, element: Element::Neutral as u8, k: 2.0 },
                relement(),
                Tr::Apply { name: "Stun".into(), target: mob, life: 4000 },
                Tr::Apply { name: "Silence".into(), target: mob, life: 4000 },
                Tr::Apply { name: "Confuse".into(), target: mob, life: 4000 },
            ]
        );
    }
}
