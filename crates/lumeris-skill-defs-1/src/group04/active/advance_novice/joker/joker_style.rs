//! Joker skill: joker style, a level-dependent debuff or slow followed by a physical attack.
//! Registered ids: 2519.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::slow_foot};
use lumeris_map_core::combat::damage::{physical_attack_1, physical_attack_2};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group04::partner::partner_support_skills::common::{bc, welem};

/// Always castable at every level, also without a right-hand weapon.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `arg_type` Attack; lv1: `default_buff("JokerStyle1", 5000)` (STR -10) on d, then one `physical_attack_1`
/// (weapon element, 10.5); lv2: `can_addition_apply_default(SlowFoot, 50)` → `slow_foot(1250)`, then 3 hits of
/// `physical_attack_2` (weapon element, 3.0), `delay_rate` 4.5; lv3: `default_buff("JokerStyle3", 5000)` (status
/// packets only), then `physical_attack_1` (weapon element, 10.5).
/// RNG: lv2 `w.rnd(0, 99)` → [`physical_attack_2` draws]; lv1/lv3 [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.arg_type = SkillArgType::Attack;
    match lv {
        1 | 3 => {
            let (name, beh) = if lv == 1 {
                ("JokerStyle1", FnBehavior { start: Some(start1), end: Some(end1), ..Default::default() })
            } else {
                ("JokerStyle3", FnBehavior { start: Some(packets), end: Some(packets), ..Default::default() })
            };
            additions::apply(w, d, default_buff(arg.skill.clone(), name, 5000, 5000, beh));
            let e = welem(w, s);
            physical_attack_1(w, s, d, arg, e, 10.5);
        }
        2 => {
            // slow-foot roll
            if can_addition_apply_default(w, s, d, DefaultAdditions::SlowFoot, 50) {
                let b = slow_foot(w, arg.skill.clone(), d, 750 + 250 * i32::from(lv));
                additions::apply(w, d, b);
            }
            arg.delay_rate = 4.5;
            let e = welem(w, s);
            physical_attack_2(w, s, &[d; 3], arg, e, 3.0);
        }
        _ => {}
    }
}

fn str_by(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.str_skill = x.status.str_skill.wrapping_add(v);
    }
    bc(w, a, true);
}

/// "JokerStyle1" start: STR -10.
fn start1(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    str_by(w, a, -10);
}

/// "JokerStyle1" end: STR +10.
fn end1(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    str_by(w, a, 10);
}

/// "JokerStyle3" start and end: only resend the status.
fn packets(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    #[test]
    fn joker_style_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS_PC_MOB);
        fcast!(fx, 2519, pc, mob, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [
                Tr::Apply { name: "JokerStyle1".into(), target: fx.mob, life: 5000 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 10.5, def_type: 0, overload: 1 },
            ]
        );
        assert_eq!(fx.t.w.actor(fx.mob).unwrap().status.str_skill, -10);
    }

    /// lv2: draw 49 < 50 → `slow_foot(1250)`, then 3 hits of k 3.0.
    #[test]
    fn joker_style_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        fx.t.w.rng_test.script.push_back(49);
        let (_, arg) = fcast!(fx, 2519, pc, mob, 2);
        assert_eq!(fx.t.w.rng_test.args()[0], (0, 99));
        assert_eq!(arg.delay_rate, 4.5);
        assert_eq!(
            fx.trace()[..2],
            [
                Tr::Apply { name: "SlowFoot".into(), target: fx.mob, life: 1250 },
                Tr::Phys { n: 3, element: Element::Neutral as u8, atk_bonus: 3.0, def_type: 0, overload: 2 },
            ]
        );
    }

    /// `try_cast` at level 2/3 without a right-hand weapon returns 0.
    #[test]
    fn joker_style_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        for lv in 1..=3 {
            let mut arg = fx.arg(2519, lv, pc, mob);
            assert_eq!(fx.t.step(|w| try_cast(w, pc, Some(mob), &mut arg)), 0);
        }
    }
}
