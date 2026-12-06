//! Swordman skill SlowBlow: a blow that may slow the target.
//! Registered ids: 2114.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{hp_damage, weapon_element};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW, one physical attack at 1.4; lv > 1 with HP_DAMAGE: `can_addition_apply_default(SlowFoot, rate)` →
/// `move_speed_down(d, ms)`. RNG: [physical attack draws] → one `can_addition_apply_default` draw in `0..=99`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.attack_type = AttackType::Blow as u8;
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, 1.4f32);
    let (rate, ms) = match lv {
        2 => (8, 3000),
        3 => (12, 4000),
        4 => (15, 5000),
        5 => (20, 6000),
        0 | 1 => return,
        // level 6+: the roll still runs with rate 0 (control_rate_bonus can make it draw)
        _ => (0, 0),
    };
    if hp_damage(arg) && can_addition_apply_default(w, s, d, DefaultAdditions::SlowFoot, rate) {
        let b = move_speed_down(w, arg.skill.clone(), d, ms);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn slow_blow_lv5_trace() {
        let mut fx = SkillFixture::new();
        let mut s = PHYS.to_vec();
        s.push(0);
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2114, pc, mob, 5);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Phys { n: 1, .. }));
        assert_eq!(t[1..], [Tr::Apply { name: "MoveSpeedDown".into(), target: mob, life: 6000 }]);
    }

    #[test]
    fn slow_blow_lv1_no_roll() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2114, pc, mob, 1);
        assert_eq!(fx.rng_args().len(), PHYS.len());
    }

    /// Level 6 (skill bonus): the roll runs with rate 0; a control_rate_bonus of 10 makes it draw once.
    #[test]
    fn slow_blow_lv6_rate0_draws_with_bonus() {
        let mut fx = SkillFixture::new();
        let mut s = PHYS.to_vec();
        s.push(98);
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(pc).expect("pc").status.control_rate_bonus = 10;
        proc_only(&mut fx, 2114, pc, mob, 6);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(fx.trace().len(), 1);
    }
}
