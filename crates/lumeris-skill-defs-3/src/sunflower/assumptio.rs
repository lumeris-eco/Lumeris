//! Assumptio: 10 s self buff that raises the defence rate.
//! Registered ids: 27055.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::{EffectArg, EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Broadcasts show-effect `{effect_id, actor_id = on, x, y}` from `from` to every actor that can see it.
pub(crate) fn effect_on(w: &mut World, from: ActorKey, on: ActorKey, effect: u32, x: u8, y: u8) {
    let e = EffectArg { effect_id: effect, actor_id: on.id.0, x, y, ..EffectArg::default() };
    broadcast(w, EventType::ShowEffect, Some(&MapEventArgs::Effect(e)), from, true);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A 10000 ms `default_buff` "Assumptio" on s, then show-effect 5446 on s from s. Nearby actors are not
/// affected. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "Assumptio", 10000, 10000, beh));
    effect_on(w, s, s, 5446, 0xFF, 0xFF);
}

/// Sets `DefRateUp` and broadcasts the buff state.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::DefRateUp, true);
    bc(w, a);
}

/// Clears `DefRateUp` and broadcasts the buff state.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::DefRateUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::common::test_flag;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr, try_};

    #[tokio::test(start_paused = true)]
    async fn assumptio_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 27055, pc, Some(mob)), 0);
        fx.t.ops(fx.sid);
        run(&mut fx, 27055, pc, mob, 1);
        assert_eq!(tr(&mut fx), [Tr::Apply { name: "Assumptio".into(), target: pc, life: 10000 }]);
        assert!(test_flag(&fx.t.w, pc, BuffFlag::DefRateUp));
        let sid = fx.sid;
        let last = fx.t.sent(sid).pop().unwrap_or_default();
        assert_eq!(last[..2], [0x06, 0x00], "SHOW_EFFECT after the buff");
        assert_eq!(last[14..16], [0xFF, 0xFF], "EffectArg x/y keep the 0xFF default");
        fx.t.advance(10000).await;
        assert!(!test_flag(&fx.t.w, pc, BuffFlag::DefRateUp));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("27055");
    }
}
