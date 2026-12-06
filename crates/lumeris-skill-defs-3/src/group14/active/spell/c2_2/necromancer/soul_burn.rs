//! Soul Burn: drains part of the target's MP. Also the burn shared with Spirit Burn.
//! Registered ids: 2316.

use lumeris_map_core::combat::numcast::{cast_i32_u32, cast_u32_f32};
use lumeris_map_core::combat::damage::AttackResult;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, show_vessel};
use lumeris_skill::kit::common::hpmpsp;
use lumeris_skill::prelude::*;

/// The MP (`sp == false`) or SP pool of a burn.
#[derive(Clone, Copy)]
pub(crate) enum Pool {
    Mp,
    Sp,
}

/// The burn of Soul Burn and Spirit Burn: `v = min(max * (0.25 + 0.15 * lv) truncated to u32, cur)`; `cur -= v`;
/// `show_vessel(d, -v)` on the pool; then the caster's HP/MP/SP update. No random draws.
// intentional: the negative vessel value shows as a heal flag; the HP/MP/SP update goes to the caster
// security: only a valid attack target is drained; without this check any target (allies, other PCs in town)
// could be drained
pub(crate) fn burn(w: &mut World, s: ActorKey, d: ActorKey, lv: u8, pool: Pool) {
    if !check_valid_attack_target(w, s, d) {
        return;
    }
    let pct = 0.25f32 + 0.15f32 * f32::from(lv);
    let Ok(a) = w.actor_mut(d) else { return };
    let (max_mp, max_sp) = (a.max_mp, a.max_sp);
    let (cur, max) = match pool {
        Pool::Mp => (&mut a.mp, max_mp),
        Pool::Sp => (&mut a.sp, max_sp),
    };
    let v = cast_u32_f32(max as f32 * pct).min(*cur);
    *cur -= v;
    let neg = cast_i32_u32(v).wrapping_neg();
    match pool {
        Pool::Mp => show_vessel(w, d, 0, neg, 0, AttackResult::Hit),
        Pool::Sp => show_vessel(w, d, 0, 0, neg, AttackResult::Hit),
    }
    hpmpsp(w, s);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The MP burn.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    burn(w, s, d, lv, Pool::Mp);
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 on the mob (MP 300 of 1000): 1000 * 0.4 truncated = 400, capped to 300; no draw.
    #[test]
    fn soul_burn_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(m) = fx.t.w.actor_mut(mob) {
            (m.mp, m.max_mp) = (300, 1000);
        }
        assert_eq!(cast(&mut fx, 2316, 1, pc, mob), 0);
        assert_eq!(fx.t.w.actor(mob).map(|m| m.mp), Ok(0));
        if let Ok(m) = fx.t.w.actor_mut(mob) {
            m.mp = 1000;
        }
        cast(&mut fx, 2316, 5, pc, mob);
        assert_eq!(
            fx.t.w.actor(mob).map(|m| m.mp),
            Ok(0),
            "(uint)(1000*1.0f) = 1000"
        );
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2316");
    }

    /// security: the caster's own MP is not burnt.
    #[test]
    fn soul_burn_needs_an_attackable_target() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(m) = fx.t.w.actor_mut(pc) {
            (m.mp, m.max_mp) = (300, 1000);
        }
        cast(&mut fx, 2316, 1, pc, pc);
        assert_eq!(fx.t.w.actor(pc).map(|m| m.mp), Ok(300));
    }
}
