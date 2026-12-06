//! Knight buff that cuts the atk2 damage the target takes.
//! Registered ids: 2063.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the `7500+2500*lv` ms "AstuteSlash" buff on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 7500 + 2500 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "AstuteSlash", life, life, beh));
}

fn set(w: &mut World, a: ActorKey, v: f32) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.damage_atk2_discount = v;
    }
}

/// Sets `damage_atk2_discount = 0.2 + 0.05*lv` (assigned, not added).
// intentional: the assignment overwrites other discount sources
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set(w, a, 0.2f32 + 0.05f32 * f32::from(lv(c)));
}

/// Resets `damage_atk2_discount` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, 0f32);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn astute_slash_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 2063, pc, pc, 2);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AstuteSlash".into(), target: pc, life: 12500 }]);
        assert!(fx.rng_args().is_empty());
        assert!((st(&fx, pc).damage_atk2_discount - 0.3).abs() < 1e-6);
        fx.t.advance(12_501).await;
        assert!(st(&fx, pc).damage_atk2_discount.abs() < f32::EPSILON);
    }
}
