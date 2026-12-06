//! Monster skill 7858: full elemental damage reduction.
//! Registered ids: 7858.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable. The skill sits in the player table, so no `before_cast` step runs for it.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the 30000 ms "ElementNull" buff on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = default_buff(arg.skill.clone(), "ElementNull", 30000, 30000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// Sets `element_damage_down_rate` to 100.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.element_damage_down_rate = 100;
    }
}

/// Sets `element_damage_down_rate` to 0; an earlier value is not restored.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.element_damage_down_rate = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    #[tokio::test(start_paused = true)]
    async fn element_null_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        fx.script([]);
        cast(&mut fx, 7858, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "ElementNull".into(), target: mob, life: 30000 }]);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.element_damage_down_rate), Ok(100));
        fx.t.advance(30_001).await;
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.element_damage_down_rate), Ok(0));
        fx.check_clean("7858");
    }
}
