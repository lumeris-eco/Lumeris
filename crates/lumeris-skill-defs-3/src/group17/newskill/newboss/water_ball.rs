//! Water Ball: a ball of water that bounces between nearby targets.
//! Registered ids: 22008.

use lumeris_db::data::gd;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::get_round_area_actors;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::prelude::*;

const MAX_COUNT: u32 = 30;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor at d's position (not stackable), then starts the ticker (due 0, period 400) with a clone of
/// the arg showing skill 22009. RNG: none.
// any caster type works, mobs included, and the placed skill actor is always removed when the chain ends
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = w.resolve(d).map(|a| (a.actor.x, a.actor.y)) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let mut skill = arg.partial_clone();
    // 22009 is absent from effect.ssp; fall back to the cast skill so the SKILL packet still has one
    if let Some(k) = gd().skills.get_skill(22009, 1) {
        skill.skill = Some(k);
    }
    let st = Ball { s, actor, map_id, skill, last: actor, last_pos: (x, y), count: 0 };
    Ticker::new("WaterBall", st, tick).start(w, 0, 400);
}

struct Ball {
    s: ActorKey,
    actor: ActorKey,
    map_id: u32,
    skill: SkillArg,
    last: ActorKey,
    /// The last known position of `last`; kept when `last` has left the world.
    last_pos: (i16, i16),
    count: u32,
}

/// Below 30 bounces, the first valid target within 500 of `last` other than `last` takes Water `magic_attack_6` with
/// factor 0.1, SKILL from `last`, and becomes `last`; none ends the chain. At 30, the task ends and the skill actor
/// is deleted. RNG: per bounce [`magic_attack_6` draws].
fn tick(w: &mut World, st: &mut Ball, me: TaskId) -> HResult {
    if st.count >= MAX_COUNT {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    if let Some(p) = w.resolve(st.last).map(|a| (a.actor.x, a.actor.y)) {
        st.last_pos = p;
    }
    let cand = get_round_area_actors(w, st.map_id, st.last_pos.0, st.last_pos.1, 500, false);
    st.skill.affected_actors.clear();
    let next = cand.into_iter().find(|&i| i != st.last && check_valid_attack_target(w, st.s, i));
    match next {
        Some(a) => {
            magic_attack_6(w, st.s, &[a], &mut st.skill, Element::Water, 0.1);
            ground::send_skill(w, st.last, &st.skill, false);
            st.last = a;
            st.count += 1;
        }
        None => st.count = MAX_COUNT,
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    /// A mob casts on the PC: the ball bounces between the PC and the partner, Water 0.1, until 30 hits.
    #[tokio::test(start_paused = true)]
    async fn water_ball_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        let n0 = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len());
        proc_only(&mut fx, 22008, mob, pc, 1);
        fx.t.advance(400 * 32).await;
        let t = fx.trace();
        let hits = t.iter().filter(|x| matches!(x, Tr::Magic { n: 1, element: 2, .. })).count();
        assert!((1..=30).contains(&hits), "{t:?}");
        assert_eq!(fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len()), n0);
    }

    /// A mob caster gets a working chain and the skill actor is cleaned up.
    #[tokio::test(start_paused = true)]
    async fn water_ball_edge_mob_caster_no_leak() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.t.w.actor_mut(pc).expect("pc").x = 30000;
        let n0 = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len());
        proc_only(&mut fx, 22008, mob, mob, 1);
        fx.t.advance(2000).await;
        assert_eq!(fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len()), n0);
    }
}
