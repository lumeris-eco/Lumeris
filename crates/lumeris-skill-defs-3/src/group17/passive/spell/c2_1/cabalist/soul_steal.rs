//! Soul Steal: a Dark hit that turns part of the damage into MP.
//! Registered ids: 2230.

use lumeris_map_core::combat::numcast::{cast_i32_u32, cast_u32_f32};
use lumeris_map_core::combat::damage::{AttackResult, physical_attack_1};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, get_possessed_actor, show_vessel};
use lumeris_skill::kit::common::hpmpsp;
use lumeris_skill::prelude::*;

/// 0 when `check_valid_attack_target` accepts the target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// Dark `physical_attack_1` with factor 1.0; a PC caster's possession host gains `mp_gain` MP (clamped to `max_mp`),
/// then `show_vessel` and hpmpsp-update.
/// RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    physical_attack_1(w, s, d, arg, Element::Dark, 1.0);
    if w.pc(s).is_err() {
        return;
    }
    let pc = get_possessed_actor(w, s);
    let mp_add = mp_gain(&arg.hp, lv);
    if let Ok(p) = w.actor_mut(pc) {
        // security: saturating, so the u32 add never wraps before the clamp
        p.mp = p.mp.saturating_add(mp_add).min(p.max_mp);
    }
    show_vessel(w, pc, 0, cast_i32_u32(mp_add).wrapping_neg(), 0, AttackResult::Hit);
    hpmpsp(w, pc);
}

/// `Σ hp * (0.15 + 0.03 * lv)` as u32; the i32 sum wraps.
// security: a negative sum (the hit healed the target) clamps to 0, so a heal never fills the MP bar
fn mp_gain(hp: &[i32], lv: u8) -> u32 {
    let sum = hp.iter().fold(0i32, |a, &h| a.wrapping_add(h)).max(0);
    cast_u32_f32(sum as f32 * (0.15f32 + 0.03f32 * f32::from(lv)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    #[test]
    fn soul_steal_try_cast() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2230, pc, mob, 1), 0);
        assert_eq!(try_(&mut fx, 2230, pc, pc, 1), -14);
    }

    /// lv 1 hit for `h`: the PC gains `h * 0.18` (as u32) MP.
    #[test]
    fn soul_steal_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(pc).expect("pc").max_mp = 1000;
        let (r, a) = cast(&mut fx, 2230, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 6, atk_bonus: 1.0, def_type: 0, overload: 1 }]);
        assert_eq!(fx.rng_args().len(), 6);
        let want = cast_u32_f32(a.hp[0].max(0) as f32 * (0.15f32 + 0.03f32));
        assert_eq!(fx.t.w.actor(pc).map(|p| p.mp), Ok(want));
        fx.check_clean("2230");
    }

    /// A healed target gives no MP; a normal sum is unchanged.
    #[test]
    fn soul_steal_edge_negative_sum_gives_nothing() {
        assert_eq!(mp_gain(&[-500], 1), 0);
        assert_eq!(mp_gain(&[100, 100], 5), 60);
    }
}
