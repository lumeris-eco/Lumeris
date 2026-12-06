//! Druid skill 3164: Flash Light, a placed light field that marks everything inside it.
//! Registered ids: 3164.

use lumeris_db::global::ActorType;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// `check_actor_skill_in_range(cast cell, range)` on the caster's map: -17 when a placed skill blocks, else 0.
pub(crate) fn blocked(w: &World, s: ActorKey, arg: &SkillArg, range: i16) -> i32 {
    let (Some(map_id), Some((x, y))) = (w.resolve(s).map(|a| a.actor.map_id), area::ground(w, s, arg)) else { return 0 };
    if check_actor_skill_in_range(w, map_id, x, y, range) { -17 } else { 0 }
}

/// -17 when a placed skill is within 100 of the cast cell.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    blocked(w, s, arg, 100)
}

struct St {
    actor: ActorKey,
    arg: SkillArg,
    lifetime: i32,
}

/// Places a skill actor at the cast cell; its ticker (due 0, period 1000 ms) runs 30 ticks, the 31st removes it.
/// RNG: none.
// the field goes on the caster's map, so a cast without a target works
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let (Some(map_id), Some((x, y))) = (w.resolve(s).map(|a| a.actor.map_id), area::ground(w, s, arg)) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    Ticker::new("FlashLight", St { actor, arg: arg.partial_clone(), lifetime: 30000 }, tick).start(w, 0, 1000);
}

/// Every mob or PC within 100 (no validity check: allies and the caster too) gets the default buff "FlashLight" for
/// 1000 ms (empty handlers; the attack code cuts the hit of a marked attacker), then SKILL from the field, not to
/// itself.
fn tick(w: &mut World, st: &mut St, me: TaskId) -> HResult {
    if st.lifetime <= 0 {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    for i in area::area(w, st.actor, 100, false) {
        if w.resolve(i).is_some_and(|a| matches!(a.actor.actor_type(), ActorType::Mob | ActorType::Pc)) {
            additions::apply(w, i, concrete::default_buff(st.arg.skill.clone(), "FlashLight", 1000));
        }
    }
    ground::send_skill(w, st.actor, &st.arg, false);
    st.lifetime -= 1000;
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// On the mob's cell: PC and mob are marked each tick (no validity filter), the mark never lapses between ticks,
    /// 30 ticks then the field goes; a second field within 100 is refused (-17).
    #[tokio::test(start_paused = true)]
    async fn flash_light_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 3164, 1, pc, Some(mob)), 0);
        let mut a = run_at(&mut fx, 3164, 1, pc, mob, mob);
        fx.t.advance(0).await;
        let tr = core(&mut fx);
        assert_eq!(tr[0], Tr::Task { name: "FlashLight".into(), due: 0 });
        assert!(tr.contains(&apply("FlashLight", pc, 1000)) && tr.contains(&apply("FlashLight", mob, 1000)));
        assert!(!tr.iter().any(|t| matches!(t, Tr::Apply { target, .. } if *target == fx.partner)));
        assert_eq!(try_cast(&mut fx.t.w, pc, None, &mut a), -17);
        let n = fx.t.w.actors.len();
        for _ in 0..29 {
            fx.t.advance(1000).await;
            assert!(additions::has(&fx.t.w, mob, "FlashLight"));
        }
        fx.t.advance(1000).await;
        assert_eq!(fx.t.w.actors.len(), n - 1);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3164");
    }
}
