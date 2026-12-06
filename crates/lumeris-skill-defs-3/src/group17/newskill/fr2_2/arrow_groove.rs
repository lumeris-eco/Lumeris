//! Arrow Groove: a bullet that runs along a path, pushing and hitting what it passes.
//! Registered ids: 2386.
//!
//! The Groove bullet (`kit::groove`) with its own factor table and a physical attack; kept separate because the body
//! differs (no FortressCircleSEQ/SolidBody skip, physical damage).

use lumeris_db::actor::{Actor, ActorSkill};
use lumeris_db::global::{ActorType, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::mob_ai::on_path_interrupt;
use lumeris_skill::path::find_path;
use lumeris_skill::prelude::*;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places an `ActorSkill` (speed 500) on the caster, builds the cell path to the cast cell plus one extrapolated
/// cell, then starts the ticker (due 200, period 200), element Neutral. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let from = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
    let mut path = find_path(info, from, (arg.x, arg.y));
    let prev = match path.len() {
        0 => None,
        1 => Some(from),
        n => Some(path[n - 2]),
    };
    if let (Some(&last), Some(prev)) = (path.last(), prev) {
        let next = |l: u8, p: u8| cast_u8(2 * i32::from(l) - i32::from(p));
        path.push((next(last.0, prev.0), next(last.1, prev.1)));
    }
    // the speed is set before the appear broadcast: the skill-appear packet (0x13A1) carries it
    let mut a = Actor::Skill(Box::new(ActorSkill::new(arg.skill.clone().unwrap_or_default(), s)));
    (a.map_id, a.x, a.y) = (map_id, x, y);
    a.set_speed(500);
    let Some(actor) = ground::place_actor(w, a, HandlerKind::Null) else { return };
    let level = arg.skill.as_ref().map_or(0, |k| k.level);
    let st = Groove { s, actor, arg: arg.partial_clone(), path, count: 0, factor: factor(level), level, stop: false };
    Ticker::new("ArrowGroove", st, tick).start(w, 200, 200);
}

/// The damage factor by level: 12 / 15 / 16 / 17.5 / 28, else 1.
fn factor(level: u8) -> f32 {
    match level {
        1 => 12.0,
        2 => 15.0,
        3 => 16.0,
        4 => 17.5,
        5 => 28.0,
        _ => 1.0,
    }
}

struct Groove {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    path: Vec<(u8, u8)>,
    count: usize,
    factor: f32,
    level: u8,
    stop: bool,
}

fn end(w: &mut World, st: &Groove, me: TaskId) {
    w.deactivate_task(me);
    ground::remove(w, st.actor);
}

/// One path cell per tick; valid targets within 50 are stiffened 400 ms and pushed to the next cell, then
/// `physical_attack_2(Neutral, factor)` and SKILL from the bullet; a blocked next cell stops the bullet the second
/// time. RNG: per tick [`physical_attack_2` draws].
fn tick(w: &mut World, st: &mut Groove, me: TaskId) -> HResult {
    if st.path.len() <= st.count + 1 || st.count > usize::from(st.level) + 2 {
        end(w, st, me);
        return Ok(());
    }
    body(w, st, me);
    st.count += 1;
    Ok(())
}

/// One tick's work; a failed lookup ends the tick early with nothing more done.
fn body(w: &mut World, st: &mut Groove, me: TaskId) {
    let Some(map_id) = w.resolve(st.actor).map(|a| a.actor.map_id) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let cell = |c: (u8, u8)| [pos_x8to16(c.0, info.width), pos_y8to16(c.1, info.height), 0];
    let (p, p2) = (st.path[st.count], st.path[st.count + 1]);
    let (pos, pos2) = (cell(p), cell(p2));
    move_actor(w, MoveKind::Start, st.actor, pos, 0, 200, false, MoveType::RUN);
    let affected: Vec<_> = area::area(w, st.actor, 50, false).into_iter().filter(|&i| check_valid_attack_target(w, st.s, i)).collect();
    // an extrapolated cell outside the map ends this tick with nothing more done
    let Some(walk) = info.walkable_at(p2.0, p2.1) else { return };
    if !area::area_xy(w, map_id, pos2[0], pos2[1], 50, true).is_empty() || walk != 2 {
        if st.stop {
            end(w, st, me);
            return;
        }
        st.stop = true;
    }
    let skill = st.arg.skill.clone();
    for &i in &affected {
        let b = stiff(w, skill.clone(), i, 400);
        additions::apply(w, i, b);
        move_actor(w, MoveKind::Start, i, pos2, 500, 500, true, MoveType::RUN);
        // mobs, pets and shadows all get their AI path interrupted, as a push back does; the tick's damage still
        // lands on every one of them
        if matches!(w.resolve(i).map(|a| a.actor.actor_type()), Some(ActorType::Mob | ActorType::Pet | ActorType::Shadow)) {
            on_path_interrupt(w, i);
        }
    }
    st.arg.affected_actors.clear();
    physical_attack_2(w, st.s, &affected, &mut st.arg, Element::Neutral, st.factor);
    ground::send_skill(w, st.actor, &st.arg, false);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn arrow_groove_factor_table() {
        assert_eq!([1, 2, 3, 4, 5, 6].map(factor), [12.0, 15.0, 16.0, 17.5, 28.0, 1.0]);
    }

    /// PC (228,27) fires at (231,27) at lv 1 through the mob at (229,27): ticks push and hit it with the lv 1
    /// factor 12; the bullet is deleted at the end.
    #[tokio::test(start_paused = true)]
    async fn arrow_groove_lv1_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let pc = fx.pc;
        let n0 = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len());
        let mut a = arg(&fx, 2386, pc, pc, 1);
        (a.x, a.y) = (231, 27);
        fx.t.step(|w| proc(w, pc, pc, &mut a, 1));
        assert_eq!(fx.trace(), [Tr::Task { name: "ArrowGroove".into(), due: 200 }]);
        fx.t.advance(200 * 3).await;
        let t = fx.trace();
        assert!(t.iter().any(|x| matches!(x, Tr::Phys { atk_bonus, .. } if *atk_bonus == 12.0)), "{t:?}");
        fx.t.advance(200 * 3).await;
        assert_eq!(fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len()), n0);
    }

    /// The bullet appears with speed 500 (set before it is placed, so the appear packet carries it).
    #[tokio::test(start_paused = true)]
    async fn arrow_groove_appear_speed_500() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, sid) = (fx.pc, fx.sid);
        let mut a = arg(&fx, 2386, pc, pc, 1);
        (a.x, a.y) = (231, 27);
        fx.t.step(|w| proc(w, pc, pc, &mut a, 1));
        let sent = fx.t.sent(sid);
        let p = sent.iter().find(|p| p.get(..2) == Some(&[0x13, 0xA1][..])).expect("skill appear");
        assert_eq!(p.get(10..12), Some(&500u16.to_be_bytes()[..]), "{p:?}");
    }

    /// A pet in the bullet's path is pushed and hit like a mob.
    #[tokio::test(start_paused = true)]
    async fn arrow_groove_edge_pet_target_is_hit() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let mob = fx.mob;
        let (mx, my) = fx.t.w.actor(mob).map(|a| (a.x, a.y)).expect("mob");
        let pet = put(fx.w(), lumeris_db::actor::Actor::Pet(Box::default()), HandlerKind::Pet, mx + 100, my);
        let info = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.info).expect("map");
        let mut a = arg(&fx, 2386, mob, mob, 1);
        (a.x, a.y) = (pos_x16to8(mx + 400, info.width), pos_y16to8(my, info.height));
        fx.t.step(|w| proc(w, mob, mob, &mut a, 1));
        fx.t.advance(201).await;
        let t = fx.trace();
        assert!(t.iter().any(|x| matches!(x, Tr::Phys { n: 1, atk_bonus, .. } if *atk_bonus == 12.0)), "{t:?}");
        assert!(hp(&fx, pet) < 1000);
    }
}
