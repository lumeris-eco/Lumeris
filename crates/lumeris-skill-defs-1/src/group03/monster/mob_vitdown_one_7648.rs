//! MobVitdownOne: lowers a PC's VIT by 5%.
//! Registered ids: 7648.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

const KEY: &str = "MobVitdownOne_vit";

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the `MobVitdownOne` buff (10000 ms) on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = default_buff(arg.skill.clone(), "MobVitdownOne", 10000, 10000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// PCs only: `v = -(vit * 0.05)` (f32, truncated to i32), `vit_skill += v` (as i16), sets `VITDown` and
/// broadcasts `BuffChange`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(pc) = w.pc_mut(a) else { return };
    let v = cast_i32_f32(f32::from(pc.vit) * 0.05f32).wrapping_neg();
    c.set_var(KEY, v);
    pc.status.vit_skill = pc.status.vit_skill.wrapping_add(cast_i16(v));
    pc.buff.set(BuffFlag::VITDown, true);
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Takes the penalty back off, clears `VITDown` and broadcasts `BuffChange`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(pc) = w.pc_mut(a) else { return };
    pc.status.vit_skill = pc.status.vit_skill.wrapping_sub(cast_i16(c.var(KEY)));
    pc.buff.set(BuffFlag::VITDown, false);
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC with Vit 100: vit_skill -5 and VITDown for 10000 ms, reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn mob_vitdown_one_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.vit = 100;
        }
        let before = fx.t.w.actor(pc).map(|a| a.status.vit_skill).unwrap_or_default();
        fx.script([]);
        cast(&mut fx, 7648, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobVitdownOne".into(), target: pc, life: 10000 }]);
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.vit_skill - before, a.buff.test(BuffFlag::VITDown)), (-5, true));
        fx.t.advance(10_001).await;
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.vit_skill, a.buff.test(BuffFlag::VITDown)), (before, false));
        fx.check_clean("7648");
    }

    /// A mob target gets the buff with no effect.
    #[test]
    fn mob_vitdown_one_mob_target() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        cast(&mut fx, 7648, pc, mob, 1);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.vit_skill), Ok(0));
    }
}
