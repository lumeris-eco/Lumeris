//! Swordman skill ConfuseBlow: a blow that may confuse.
//! Registered ids: 2112.

use lumeris_db::global::{AbnormalStatus, AttackType};
use lumeris_map_core::combat::additions::{self, concrete::confuse};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::addition_apply;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{hp_damage, weapon_element};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW, one physical attack at 1.4; on HP_DAMAGE `addition_apply(rate, ms, Confused)` and `confuse(d, t)` when
/// t > 0. RNG: [physical attack draws] → one `addition_apply` draw in `0..=99` (HP_DAMAGE only).
// `addition_apply` returns 0 for a non-mob target after the same one draw, so a PC is never confused.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.attack_type = AttackType::Blow as u8;
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, 1.4f32);
    if !hp_damage(arg) {
        return;
    }
    let (rate, ms) = match lv {
        2 => (120, 7000),
        3 => (140, 8000),
        4 => (160, 9000),
        5 => (180, 10000),
        _ => (100, 6000),
    };
    let t = addition_apply(w, s, d, rate, ms, Some(AbnormalStatus::Confused), 0);
    if t > 0 {
        let b = confuse(w, arg.skill.clone(), d, t);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn confuse_blow_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2112, pc, mob, 1);
        assert_eq!(arg.attack_type, AttackType::Blow as u8);
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Phys { n: 1, atk_bonus, .. } if (atk_bonus - 1.4).abs() < 1e-6));
        if hp_damage(&arg) {
            assert_eq!(fx.t.w.rng_test.args().last(), Some(&(0, 99)));
        }
    }

    /// A PC target takes the hit and the draw, and is never confused.
    #[test]
    fn confuse_blow_pc_target_draw() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2112, mob, pc, 5);
        assert!(!additions::has(&fx.t.w, pc, "Confuse"));
        if hp_damage(&arg) {
            assert_eq!(fx.t.w.rng_test.args().last(), Some(&(0, 99)));
        }
    }
}
