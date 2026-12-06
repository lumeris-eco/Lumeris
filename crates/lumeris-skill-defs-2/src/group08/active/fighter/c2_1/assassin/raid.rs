//! Assassin skill Raid: an attack out of hiding that may stun.
//! Registered ids: 2384.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::{DefType, physical_attack_6};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

const FACTORS: [f32; 6] = [0f32, 6.5, 7.0, 7.25, 7.5, 8.0];

/// Needs `"Hiding"` or `"Cloaking"`, else -12.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Hiding") || additions::has(w, s, "Cloaking") { 0 } else { -12 }
}

/// `physical_attack_6(Def, Neutral, 0, f, false, 0, false, 0, 30+5*lv)`, then
/// `can_addition_apply_default(Stun, 25+5*lv)` → `stun(d, 5000+1000*lv)`.
/// RNG: [physical attack draws] → one `can_addition_apply_default` draw in `0..=99`.
// Level 6 is past the factor table: nothing happens, no hit and no roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(&f) = FACTORS.get(usize::from(lv)) else { return };
    let l = i32::from(lv);
    physical_attack_6(w, s, &[d], arg, DefType::Def, Element::Neutral, 0, f, false, 0f32, false, 0, 30 + 5 * l);
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stun, 25 + 5 * l) {
        let b = stun(w, arg.skill.clone(), d, 5000 + 1000 * l);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 2: `physical_attack_6` at 7.0 Neutral, then the stun roll 34 < 35 lands for 7000 ms.
    #[test]
    fn raid_lv2_trace() {
        let mut fx = SkillFixture::new();
        let mut s = PHYS.to_vec();
        s.push(34);
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2384, pc, mob, 2);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let t = fx.trace();
        assert!(
            matches!(t[0], Tr::Phys { n: 1, element: 0, atk_bonus, overload: 6, .. } if (atk_bonus - 7.0).abs() < 1e-6)
        );
        assert_eq!(t[1..], [Tr::Apply { name: "Stun".into(), target: mob, life: 7000 }]);
    }

    #[test]
    fn raid_try_cast_needs_hiding() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2384, pc, mob, 1).0, -12);
        proc_only(&mut fx, 2042, pc, pc, 1);
        fx.trace();
        let e = entry(2384);
        let mut arg = fx.arg(2384, 1, pc, mob);
        assert_eq!(fx.t.step(|w| (e.try_cast)(w, pc, Some(mob), &mut arg)), 0);
    }

    /// Level 6 is past the factor table: nothing happens.
    #[test]
    fn raid_lv6_no_effect() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2384, pc, mob, 6);
        assert!(fx.trace().is_empty());
    }
}
