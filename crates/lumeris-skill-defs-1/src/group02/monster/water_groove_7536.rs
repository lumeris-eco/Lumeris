//! Monster skill Water Groove: a water wave that walks toward the cast cell and hits every cell it enters.
//! Registered ids: 7536.

use lumeris_db::actor::{Actor, ActorSkill};
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::path_interrupt;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{current_key, drop_actor, insert_actor, register_actor};
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_map_core::world::visibility::on_actor_visibility_change;
use lumeris_skill::kit::area::{area_xy, targets};
use lumeris_skill::kit::ground;
use lumeris_skill::kit::ticker::Ticker;
use lumeris_skill::path::find_path;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor at the caster (speed 500) that walks the `find_path` path to the cast cell, extended by one
/// node; a 200/200 ms ticker hits each cell it enters. RNG: none here (the ticks make the magic attack draws).
// security: without `arg.skill` nothing is placed, so no registered actor is left on the map forever
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(skill) = arg.skill.clone() else { return };
    let Some(sa) = w.resolve(s) else { return };
    let (map_id, x, y) = (sa.actor.map_id, sa.actor.x, sa.actor.y);
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let from = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
    let mut path = find_path(info, from, (arg.x, arg.y));
    let ext = |a: u8, b: u8| cast_u8(2 * i32::from(a) - i32::from(b));
    if let [.., p, l] = path[..] {
        path.push((ext(l.0, p.0), ext(l.1, p.1)));
    } else if let [l] = path[..] {
        path.push((ext(l.0, from.0), ext(l.1, from.1)));
    }
    let mut a = Actor::Skill(Box::new(ActorSkill::new(skill.clone(), s)));
    (a.map_id, a.x, a.y) = (map_id, x, y);
    a.set_speed(500);
    let k = insert_actor(w, a, HandlerKind::Null);
    if !register_actor(w, k, map_id) {
        drop_actor(w, k);
        return;
    }
    let Some(actor) = current_key(w, k) else { return };
    if let Ok(a) = w.actor_mut(actor) {
        a.invisible = false;
    }
    on_actor_visibility_change(w, actor);
    let factor = match skill.level {
        1 => 1.9f32,
        2 => 1.35,
        3 => 1.85,
        4 => 1.45,
        5 => 2.15,
        _ => 1.0,
    };
    let g = Groove { caster: s, actor, skill: arg.partial_clone(), level: skill.level, map_id, path, count: 0, factor, stop: false };
    Ticker::new("WaterGroove", g, tick).start(w, 200, 200);
}

/// State of the walking water actor's ticker.
struct Groove {
    caster: ActorKey,
    actor: ActorKey,
    skill: SkillArg,
    level: u8,
    map_id: u32,
    path: Vec<(u8, u8)>,
    count: usize,
    factor: f32,
    stop: bool,
}

fn end(w: &mut World, g: &Groove, me: TaskId) {
    w.deactivate_task(me);
    ground::remove(w, g.actor);
}

/// Stops after the last path cell or `level + 3` hit ticks. RNG: the magic attack draws of `hit`.
fn tick(w: &mut World, g: &mut Groove, me: TaskId) -> HResult {
    if g.path.len() <= g.count + 1 || g.count > usize::from(g.level) + 2 {
        end(w, g, me);
        return Ok(());
    }
    if hit(w, g, me) {
        return Ok(());
    }
    g.count += 1;
    Ok(())
}

/// One hit tick: move to `path[count]`, then `stiff` for 400 ms, a path interrupt and a Water `magic_attack_6`,
/// factor `factor`, on the valid actors within 50. The second blocked look-ahead ends the skill (returns true). A
/// wrapped node outside `walkable` wastes the tick: returns false before any hit.
fn hit(w: &mut World, g: &mut Groove, me: TaskId) -> bool {
    let Some(info) = w.maps.get(&g.map_id).map(|m| m.info) else { return false };
    let (p, p2) = (g.path[g.count], g.path[g.count + 1]);
    let pos = [pos_x8to16(p.0, info.width), pos_y8to16(p.1, info.height), 0];
    let pos2 = (pos_x8to16(p2.0, info.width), pos_y8to16(p2.1, info.height));
    move_actor(w, MoveKind::Start, g.actor, pos, 0, 200, false, MoveType::RUN);
    let affected = targets(w, g.caster, g.actor, 50, false);
    let blocked = !area_xy(w, g.map_id, pos2.0, pos2.1, 50, true).is_empty()
        || match info.walkable_at(p2.0, p2.1) {
            Some(v) => v != 2,
            // intentional: an out-of-range look-ahead wastes the tick; the index is bounds-checked
            None => return false,
        };
    if blocked {
        if g.stop {
            // the whole tick runs under the single world lock, so there is no lock to release here
            end(w, g, me);
            return true;
        }
        g.stop = true;
    }
    for &i in &affected {
        if additions::has(w, i, "FortressCircleSEQ") || additions::has(w, i, "SolidBody") {
            continue;
        }
        let b = stiff(w, g.skill.skill.clone(), i, 400);
        additions::apply(w, i, b);
        // each actor type (PET, SHADOW and PARTNER included) gets its own AI path interrupt, and the tick goes on
        // to the damage.
        path_interrupt(w, i);
    }
    g.skill.affected_actors.clear();
    magic_attack_6(w, g.caster, &affected, &mut g.skill, Element::Water, g.factor);
    ground::send_skill(w, g.actor, &g.skill, true);
    false
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;

    fn pc_cell(fx: &SkillFixture) -> (u8, u8) {
        let info = fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.info).expect("fixture map");
        (pos_x16to8(PC_POS.0, info.width), pos_y16to8(PC_POS.1, info.height))
    }

    fn skill_actors(fx: &SkillFixture) -> usize {
        fx.t.w.actors.values().filter(|a| matches!(a.actor, Actor::Skill(_))).count()
    }

    /// PC casts lv 1 three cells east: path (x+1..x+3) + extension (x+4). Tick 1 enters the mob's cell: Stiff(400)
    /// and a Water magic attack, factor 1.9, on the mob; ticks 2-3 hit empty cells; tick 4 (`count > lv + 2`)
    /// removes the actor.
    #[tokio::test(start_paused = true)]
    async fn water_groove_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 6000]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (cx, cy) = pc_cell(&fx);
        let mut arg = fx.arg(7536, 1, pc, pc);
        arg.skill = crate::group02::global::passive::max_hp_up::tests::skill(7536, 1);
        (arg.x, arg.y) = (cx + 3, cy);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        assert_eq!(skill_actors(&fx), 1);
        assert!(fx.trace().contains(&Tr::Task { name: "WaterGroove".into(), due: 200 }));
        fx.t.advance(200).await;
        let tr: Vec<_> = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. } | Tr::Remove { .. })).collect();
        assert_eq!(
            tr,
            [Tr::Apply { name: "Stiff".into(), target: mob, life: 400 }, Tr::Magic { n: 1, element: Element::Water as u8, k: 1.9 }]
        );
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.t.advance(400).await;
        assert_eq!(skill_actors(&fx), 1);
        fx.t.advance(200).await;
        assert_eq!(skill_actors(&fx), 0);
        fx.check_clean("7536");
    }

    /// Without `arg.skill` nothing is placed, so no registered actor leaks.
    #[test]
    fn water_groove_without_skill_places_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let mut arg = fx.arg(7536, 1, pc, pc);
        arg.skill = None;
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        assert_eq!(skill_actors(&fx), 0);
    }

    /// A mob casts on the partner's cell (one cell north-west of it): the partner gets Stiff(400) and the tick's
    /// magic attack and packet still run.
    #[tokio::test(start_paused = true)]
    async fn water_groove_edge_partner_cast() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        let (mob, partner) = (fx.mob, fx.partner);
        let (cx, cy) = pc_cell(&fx);
        let mut arg = fx.arg(7536, 1, mob, mob);
        arg.skill = crate::group02::global::passive::max_hp_up::tests::skill(7536, 1);
        (arg.x, arg.y) = (cx, cy - 1);
        fx.t.step(|w| proc(w, mob, mob, &mut arg, 1));
        fx.trace();
        fx.t.advance(200).await;
        let tr: Vec<_> = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. } | Tr::Remove { .. })).collect();
        assert_eq!(
            tr,
            [Tr::Apply { name: "Stiff".into(), target: partner, life: 400 }, Tr::Magic { n: 1, element: Element::Water as u8, k: 1.9 }]
        );
        assert_eq!(fx.rng_args(), [(0, 0)]);
    }

    /// A wrapped byte node outside `walkable`, bounds-checked: on a 4x4 map the look-ahead (255, 0) is out of range,
    /// so the tick is wasted (no hit), `count` still advances, no panic.
    #[test]
    fn water_groove_edge_wrapped_node() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let info = lumeris_db::map::MapInfo { id: 1, width: 4, height: 4, walkable: vec![2; 16].into(), ..Default::default() };
        fx.t.w.maps.insert(1, lumeris_map_core::world::map::Map::new(Box::leak(Box::new(info))));
        let path = vec![(0, 0), (255, 0), (1, 1)];
        let mut g =
            Groove { caster: fx.pc, actor: ActorKey::default(), skill: SkillArg::default(), level: 1, map_id: 1, path, count: 0, factor: 1.9, stop: false };
        let r = fx.t.step(|w| tick(w, &mut g, TaskId::default()));
        assert!(r.is_ok());
        assert_eq!(g.count, 1);
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Magic { .. })));
    }
}
