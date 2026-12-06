//! Dead March (Bard): a magic blast around the caster with a chance of five status effects on each target.
//! Registered ids: 3323.

use lumeris_map_core::combat::additions::concrete::{cannot_move, confuse, move_speed_down, silence, stun};
use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_skill::kit::area;
use lumeris_skill::kit::common::is_boss;
use lumeris_skill::prelude::*;

use super::change_music::strings;

/// Needs strings (see `strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// A neutral magic attack (`1.0 + 0.5 * lv`) on the valid targets within 300 of the caster, then each non-boss,
/// non-self, still valid target rolls `Stun`, `SlowFoot`, `Silence`, `CannotMove`, `Confuse` at `10 * lv`, 4000 ms
/// each. RNG: the magic attack draws, then five draws `next(0, 99)` per target, in that order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 10 * i32::from(lv);
    let factor = 1.0f32 + 0.5f32 * f32::from(lv);
    let life = 4000;
    let list = area::targets(w, s, s, 300, false);
    magic_attack_6(w, s, &list, arg, Element::Neutral, factor);
    for act in list {
        if is_boss(w, act) || act == s || !check_valid_attack_target(w, s, act) {
            continue;
        }
        let sk = arg.skill.clone();
        // stun draw
        if can_addition_apply_default(w, s, act, DefaultAdditions::Stun, rate) {
            let b = stun(w, sk.clone(), act, life);
            additions::apply(w, act, b);
        }
        // slow draw
        if can_addition_apply_default(w, s, act, DefaultAdditions::SlowFoot, rate) {
            let b = move_speed_down(w, sk.clone(), act, life);
            additions::apply(w, act, b);
        }
        // silence draw
        if can_addition_apply_default(w, s, act, DefaultAdditions::Silence, rate) {
            let b = silence(w, sk.clone(), act, life);
            additions::apply(w, act, b);
        }
        // cannot-move draw
        if can_addition_apply_default(w, s, act, DefaultAdditions::CannotMove, rate) {
            additions::apply(w, act, cannot_move(sk.clone(), life));
        }
        // confuse draw
        if can_addition_apply_default(w, s, act, DefaultAdditions::Confuse, rate) {
            let b = confuse(w, sk, act, life);
            additions::apply(w, act, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 5 PC→mob: one magic attack (k 3.5), then 5 rolls at 50: the hits (0) apply `Stun` and `Confuse`.
    #[test]
    fn dead_march_lv5_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3323, pc, mob, 5).0, -5);
        give_strings(&mut fx);
        fx.script([MAG[0], MAG[1], 0, 50, 50, 50, 0]);
        assert_eq!(cast(&mut fx, 3323, pc, mob, 5).0, 0);
        assert_eq!(fx.rng_args().len(), 7);
        let tr = fx.trace();
        assert!(tr.contains(&magic(1, Element::Neutral, 1.0f32 + 0.5f32 * 5.0)));
        assert_eq!(adds(&fx, mob).iter().filter(|n| n.as_str() == "Stun" || n.as_str() == "Confuse").count(), 2);
        assert!(!additions::has(&fx.t.w, mob, "Silence"));
        fx.check_clean("3323");
    }
}
