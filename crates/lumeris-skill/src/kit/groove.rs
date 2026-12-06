//! The Groove bullet body: the shared skill body the Groove skills call.

use lumeris_db::actor::{Actor, ActorSkill};
use lumeris_db::global::{ActorType, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use crate::kit::{Ticker, area, ground};
use crate::mob_ai::on_path_interrupt;
use crate::path::find_path;
use crate::prelude::*;

/// Places an `ActorSkill` (speed 500) on the caster, builds the cell path from the caster to the cast cell plus one
/// extrapolated cell, then starts the bullet ticker (first tick at 200 ms, period 200 ms). RNG: none.
pub fn proc_sub(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, element: Element) {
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
    // the speed is set before the appear broadcast: the skill actor's appear packet carries it
    let mut a = Actor::Skill(Box::new(ActorSkill::new(arg.skill.clone().unwrap_or_default(), s)));
    (a.map_id, a.x, a.y) = (map_id, x, y);
    a.set_speed(500);
    let Some(actor) = ground::place_actor(w, a, HandlerKind::Null) else { return };
    let level = arg.skill.as_ref().map_or(0, |k| k.level);
    let st = Groove { s, actor, arg: arg.partial_clone(), path, count: 0, factor: factor(level), level, element, stop: false };
    Ticker::new("Groove", st, tick).start(w, 200, 200);
}

/// The damage factor by the arg's skill level.
// intentional: the table is not monotonic
fn factor(level: u8) -> f32 {
    match level {
        1 => 1.9,
        2 => 1.35,
        3 => 1.85,
        4 => 1.45,
        5 => 2.15,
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
    element: Element,
    stop: bool,
}

fn end(w: &mut World, st: &Groove, me: TaskId) {
    w.deactivate_task(me);
    ground::remove(w, st.actor);
}

/// One bullet tick: the bullet steps one path cell per tick; valid targets within 50 are stiffened 400 ms and pushed
/// to the next cell, then `magic_attack_6(element, factor)` and SKILL from the bullet. A
/// blocked next cell (an actor on it, or not walkable) stops the bullet on the second time.
/// RNG: per tick [`magic_attack_6` draws].
fn tick(w: &mut World, st: &mut Groove, me: TaskId) -> HResult {
    if st.path.len() <= st.count + 1 || st.count > usize::from(st.level) + 2 {
        end(w, st, me);
        return Ok(());
    }
    body(w, st, me);
    st.count += 1;
    Ok(())
}

/// The body of one tick; any early `return` ends this tick's work, and the tick counter still advances.
// The blocked-stop path takes no lock of its own.
fn body(w: &mut World, st: &mut Groove, me: TaskId) {
    let Some(map_id) = w.resolve(st.actor).map(|a| a.actor.map_id) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let cell = |c: (u8, u8)| [pos_x8to16(c.0, info.width), pos_y8to16(c.1, info.height), 0];
    let (p, p2) = (st.path[st.count], st.path[st.count + 1]);
    let (pos, pos2) = (cell(p), cell(p2));
    move_actor(w, MoveKind::Start, st.actor, pos, 0, 200, false, MoveType::RUN);
    let affected: Vec<_> = area::area(w, st.actor, 50, false).into_iter().filter(|&i| check_valid_attack_target(w, st.s, i)).collect();
    // an extrapolated cell outside the map ends this tick's work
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
        if additions::has(w, i, "FortressCircleSEQ") || additions::has(w, i, "SolidBody") {
            continue;
        }
        let b = concrete::stiff(w, skill.clone(), i, 400);
        additions::apply(w, i, b);
        move_actor(w, MoveKind::Start, i, pos2, 500, 500, true, MoveType::RUN);
        match w.resolve(i).map(|a| a.actor.actor_type()) {
            Some(ActorType::Mob) => on_path_interrupt(w, i),
            // intentional: a pet, shadow or partner target ends the tick body here (no damage, no SKILL) after it
            // has been pushed
            Some(ActorType::Pet | ActorType::Shadow | ActorType::Partner) => return,
            _ => {}
        }
    }
    st.arg.affected_actors.clear();
    magic_attack_6(w, st.s, &affected, &mut st.arg, st.element, st.factor);
    ground::send_skill(w, st.actor, &st.arg, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groove_factor_table() {
        assert_eq!([1, 2, 3, 4, 5, 6].map(factor), [1.9, 1.35, 1.85, 1.45, 2.15, 1.0]);
    }
}
