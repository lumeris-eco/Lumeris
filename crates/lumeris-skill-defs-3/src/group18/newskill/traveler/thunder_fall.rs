//! ThunderFall: Traveler skill that strikes wind magic along the straight path from the caster to the cast cell.
//! Registered ids: 23002.

use lumeris_db::data::gd;
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::geom::get_straight_path;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::get_round_area_actors;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor at the cast cell (not stackable) and starts the path ticker: the tick arg is a copy with skill
/// `get_skill(23003, 1)` (when that row is missing the client gets skill id 0; intentional) keeping the cast's
/// `d_actor`; the straight cell path from the caster's cell to the cast cell; due 0, period 200 ms. RNG: none.
// any caster works, PC or not; the copy has its own target list, so the cast arg's list is never cleared
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((map_id, sx, sy)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let (x, y) = (pos_x8to16(arg.x, info.width), pos_y8to16(arg.y, info.height));
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let mut skill = arg.partial_clone();
    skill.affected_actors.clear();
    skill.skill = gd().skills.get_skill(23003, 1);
    let path = get_straight_path((pos_x16to8(sx, info.width), pos_y16to8(sy, info.height)), (arg.x, arg.y));
    let st = Fall { s, actor, map_id, skill, path, count: 0 };
    Ticker::new("ThunderFall", st, tick).start(w, 0, 200);
}

struct Fall {
    s: ActorKey,
    actor: ActorKey,
    map_id: u32,
    skill: SkillArg,
    path: Vec<(u8, u8)>,
    count: usize,
}

/// One path cell per tick: `magic_attack_6(valid targets within 150, Wind, 1)` and SKILL from the skill actor; past
/// the end the task ends and the actor is deleted.
/// RNG: per tick [magic attack draws].
fn tick(w: &mut World, st: &mut Fall, me: TaskId) -> HResult {
    let (Some(&(cx, cy)), Some(info)) = (st.path.get(st.count), w.maps.get(&st.map_id).map(|m| m.info)) else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    };
    (st.skill.x, st.skill.y) = (cx, cy);
    let (px, py) = (pos_x8to16(cx, info.width), pos_y8to16(cy, info.height));
    let list: Vec<_> =
        get_round_area_actors(w, st.map_id, px, py, 150, false).into_iter().filter(|&i| check_valid_attack_target(w, st.s, i)).collect();
    st.skill.affected_actors.clear();
    magic_attack_6(w, st.s, &list, &mut st.skill, Element::Wind, 1.0);
    ground::send_skill(w, st.actor, &st.skill, false);
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    /// The PC fires two cells east through the mob: the mob is hit, the actor is gone after the path.
    #[tokio::test(start_paused = true)]
    async fn thunder_fall_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let n0 = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len());
        let info = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.info).expect("map");
        let mut a = arg(&fx, 23002, pc, mob, 1);
        (a.x, a.y) = (pos_x16to8(10250, info.width), pos_y16to8(10050, info.height));
        fx.t.step(|w| proc(w, pc, mob, &mut a, 1));
        fx.t.advance(200 * 3).await;
        let t = fx.trace();
        assert!(t.iter().any(|x| matches!(x, Tr::Magic { element: 3, .. })), "{t:?}");
        assert!(hp(&fx, mob) < 1000);
        assert_eq!(fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len()), n0);
    }

    /// Known `get_straight_path` results (ties round to even: the first two differ from `f64::round`).
    #[test]
    fn thunder_fall_straight_path_vectors() {
        type Cell = (u8, u8);
        let v: [(Cell, Cell, &[Cell]); 7] = [
            ((10, 10), (14, 11), &[(11, 10), (12, 10), (13, 11), (14, 11)]),
            ((10, 10), (14, 12), &[(11, 10), (12, 11), (13, 12), (14, 12)]),
            ((10, 10), (12, 16), &[(10, 11), (11, 12), (11, 13), (11, 14), (12, 15), (12, 16)]),
            ((10, 10), (6, 9), &[(9, 10), (8, 10), (7, 9), (6, 9)]),
            ((10, 10), (13, 11), &[(11, 10), (12, 11), (13, 11)]),
            ((10, 10), (10, 13), &[(10, 11), (10, 12), (10, 13)]),
            ((10, 10), (10, 10), &[]),
        ];
        for (from, to, want) in v {
            assert_eq!(get_straight_path(from, to), want, "{from:?} -> {to:?}");
        }
    }

    /// A mob caster gets a working path, the cast arg's
    /// list is untouched by the ticks and the skill actor is deleted at the end.
    #[tokio::test(start_paused = true)]
    async fn thunder_fall_edge_mob_caster_own_list() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        let n0 = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len());
        let mut a = arg(&fx, 23002, mob, pc, 1);
        (a.x, a.y) = (228, 27);
        a.affected_actors = vec![pc];
        fx.t.step(|w| proc(w, mob, pc, &mut a, 1));
        fx.t.advance(200 * 3).await;
        assert!(fx.trace().iter().any(|x| matches!(x, Tr::Magic { element: 3, .. })));
        assert_eq!(a.affected_actors, [pc]);
        assert_eq!(fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len()), n0);
    }
}
