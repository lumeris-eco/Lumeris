//! Peng Peng's black hole: pulls everyone to one cell, slows them, and blasts the cell 5 s later.
//! Registered ids: 20017.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::show_effect_at;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::kit::area::{ground as ground_xy, targets};
use lumeris_skill::kit::ground;
use lumeris_skill::kit::ticker::Ticker;
use lumeris_skill::prelude::*;

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// Every valid target within 900 of the caster is pulled to the cast cell (`move_actor(Start, a, cell, 1000, 1000,
/// true, QUICKEN)`) and gets `MoveSpeedDown` for 4000 ms; a skill actor (no handler, not stackable) is placed there
/// and the hole's ticker (due 0, period 1000 ms) started. RNG: none here (the last tick makes the magic attack
/// draws).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = ground_xy(w, s, arg) else { return };
    for a in targets(w, s, s, 900, false) {
        move_actor(w, MoveKind::Start, a, [x, y, 0], 1000, 1000, true, MoveType::QUICKEN);
        let b = move_speed_down(w, arg.skill.clone(), a, 4000);
        additions::apply(w, a, b);
    }
    // security: a skill actor is only placed when `arg.skill` is set; without it nothing is placed
    let (Some(skill), Some(map_id)) = (arg.skill.clone(), w.resolve(s).map(|a| a.actor.map_id)) else { return };
    let Some(actor) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Hole { caster: s, actor, skill: arg.partial_clone(), count: 0, x: arg.x, y: arg.y };
    Ticker::new("Activator", st, tick).start(w, 0, 1000);
}

/// State of the hole's ticker: 5 counting ticks, then a dark magic attack with factor 3.
struct Hole {
    caster: ActorKey,
    actor: ActorKey,
    skill: SkillArg,
    count: i32,
    x: u8,
    y: u8,
}

/// Ticks 1-5 only count; tick 6 (5000 ms): a dark magic attack (x3.0) on the valid targets within 300 of the hole,
/// SKILL from the hole actor (not to itself), show-effect 5300 at the cast cell, stop the ticker, delete the hole
/// actor. RNG: the magic attack draws of tick 6.
fn tick(w: &mut World, h: &mut Hole, me: TaskId) -> HResult {
    if h.count < 5 {
        h.count += 1;
        return Ok(());
    }
    let affected = targets(w, h.caster, h.actor, 300, false);
    h.skill.affected_actors.clear();
    magic_attack_6(w, h.caster, &affected, &mut h.skill, Element::Dark, 3.0);
    ground::send_skill(w, h.actor, &h.skill, false);
    show_effect_at(w, h.actor, h.x, h.y, 5300);
    w.deactivate_task(me);
    ground::remove(w, h.actor);
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_db::actor::Actor;
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::sunflower::passive_str::tests::{arg, tr};

    fn skill_actors(fx: &SkillFixture) -> usize {
        fx.t.w.actors.values().filter(|a| matches!(a.actor, Actor::Skill(_))).count()
    }

    /// Mob casts on the PC's cell: PC and partner pulled there and slowed; the hole hits both at 5000 ms, then goes.
    #[tokio::test(start_paused = true)]
    async fn black_hole_of_pp_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let info = fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.info).expect("map");
        let mut a = arg(&fx, 20017, 1, mob, pc);
        (a.x, a.y) = (pos_x16to8(PC_POS.0, info.width), pos_y16to8(PC_POS.1, info.height));
        fx.script([0, 3500, 0]);
        fx.t.step(|w| proc(w, mob, pc, &mut a, 1));
        let t = tr(&mut fx);
        assert!(t.contains(&Tr::Apply { name: "MoveSpeedDown".into(), target: pc, life: 4000 }));
        assert_eq!(t.last(), Some(&Tr::Task { name: "Activator".into(), due: 0 }));
        assert_eq!(skill_actors(&fx), 1);
        fx.t.advance(4999).await;
        assert!(!tr(&mut fx).iter().any(|t| matches!(t, Tr::Magic { .. })));
        assert_eq!(skill_actors(&fx), 1);
        fx.t.advance(1).await;
        assert_eq!(tr(&mut fx), [Tr::Magic { n: 2, element: Element::Dark as u8, k: 3.0 }]);
        assert_eq!(skill_actors(&fx), 0);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 3500), (0, 0)], "matk PC, its armor_worn, matk partner");
        fx.check_clean("20017");
    }
}
