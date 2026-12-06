//! SomaMirage: full protection from Neutral damage for a while.
//! Registered ids: 7866.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// Applies `SomaMirage` (30000 ms) on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = default_buff(arg.skill.clone(), "SomaMirage", 30000, 30000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// `neutral_damage_down_rate = 100`.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.neutral_damage_down_rate = 100;
    }
}

/// Sets `neutral_damage_down_rate` to 0 (an earlier value is not restored).
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.neutral_damage_down_rate = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    #[tokio::test(start_paused = true)]
    async fn soma_mirage_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        fx.script([]);
        cast(&mut fx, 7866, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "SomaMirage".into(), target: mob, life: 30000 }]);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.neutral_damage_down_rate), Ok(100));
        fx.t.advance(30_001).await;
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.neutral_damage_down_rate), Ok(0));
        fx.check_clean("7866");
    }
}
