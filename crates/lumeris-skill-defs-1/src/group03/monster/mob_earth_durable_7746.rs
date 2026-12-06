//! Monster skill 7746: a lasting earth field on the target cell.
//! Registered ids: 7746.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use super::mob_doughnut_fire_wall_7607::clone_arg;

/// State of the repeating damage ticker.
struct Activator {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    lifetime: i32,
}

/// The caster's map and the ground cell, when a placement is within 300 of it: `None`.
fn free_ground(w: &World, s: ActorKey, arg: &SkillArg) -> Option<Option<(u32, i16, i16)>> {
    let map_id = w.resolve(s)?.actor.map_id;
    let (x, y) = area::ground(w, s, arg)?;
    Some((!check_actor_skill_in_range(w, map_id, x, y, 300)).then_some((map_id, x, y)))
}

/// Sets the result to -17 when a skill placement is within 300 of the ground cell. RNG: none.
pub fn before_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg, _lv: u8) {
    if free_ground(w, s, arg) == Some(None) {
        arg.result = -17;
    }
}

/// Checks the range again (returns silently), places a skill actor at the ground cell and starts the ticker
/// (due 0, period 1000 ms, lifetime 5000*lv ms). RNG: none here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // always the caster's map, so a missing target does not stop the placement
    let Some(Some((map_id, x, y))) = free_ground(w, s, arg) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Activator { s, actor, arg: clone_arg(arg), lifetime: 5000 * i32::from(lv) };
    Ticker::new("Activator", st, tick).start(w, 0, 1000);
}

/// Each second while lifetime > 0: every valid attack target within 300 of the skill actor (invisible excluded)
/// takes `physical_attack_2(Neutral, 1.9)` and the actor sends the skill packet; then the ticker stops and the
/// actor is deleted. RNG: [`physical_attack_2` draws] per tick.
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    let Some((map_id, x, y)) = w.resolve(st.actor).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else {
        w.deactivate_task(me);
        return Ok(());
    };
    if st.lifetime > 0 {
        let list: Vec<_> = area::area_xy(w, map_id, x, y, 300, false).into_iter().filter(|&a| check_valid_attack_target(w, st.s, a)).collect();
        physical_attack_2(w, st.s, &list, &mut st.arg, Element::Neutral, 1.9f32);
        ground::send_skill(w, st.actor, &st.arg, false);
        st.lifetime -= 1000;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;
    use crate::group03::monster::mob_doughnut_fire_wall_7607::tests::placements;

    /// lv 1 on the PC's cell: lifetime 5000, five ticks hit PC and partner (2 targets), deleted on the sixth tick.
    #[tokio::test(start_paused = true)]
    async fn mob_earth_durable_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script((0..10).flat_map(|_| PHYS));
        let arg = run_with(&mut fx, 7746, mob, pc, 1, |a| (a.x, a.y) = PC_CELL);
        assert_eq!(arg.result, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        fx.t.advance(0).await;
        fx.t.advance(4_000).await;
        assert_eq!(fx.rng_args().len(), 40);
        let phys = Tr::Phys { n: 2, element: Element::Neutral as u8, atk_bonus: 1.9, def_type: 0, overload: 2 };
        assert_eq!(fx.trace().iter().filter(|t| **t == phys).count(), 5);
        assert_eq!(placements(&fx), 1);
        fx.t.advance(1_000).await;
        assert_eq!(placements(&fx), 0);
        fx.check_clean("7746");
    }

    /// A target that is gone still places on the caster's map.
    #[test]
    fn mob_earth_durable_gone_target_uses_caster_map() {
        let mut fx = SkillFixture::new();
        let (mob, partner) = (fx.mob, fx.partner);
        ground::remove(&mut fx.t.w, partner);
        fx.script([]);
        let mut arg = fx.arg(7746, 1, mob, partner);
        (arg.x, arg.y) = PC_CELL;
        fx.t.step(|w| proc(w, mob, partner, &mut arg, 1));
        assert_eq!(placements(&fx), 1);
    }

    /// A second cast on the same cell: `before_cast` sets -17 and `proc` places nothing.
    #[tokio::test(start_paused = true)]
    async fn mob_earth_durable_before_cast_in_range() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        run_with(&mut fx, 7746, mob, pc, 1, |a| (a.x, a.y) = PC_CELL);
        let arg = run_with(&mut fx, 7746, mob, pc, 1, |a| (a.x, a.y) = PC_CELL);
        assert_eq!(arg.result, -17);
        let mut again = fx.arg(7746, 1, mob, pc);
        (again.x, again.y) = PC_CELL;
        fx.t.step(|w| proc(w, mob, pc, &mut again, 1));
        assert_eq!(placements(&fx), 1);
    }
}
