//! B1: a boss attack of seven elemental circles around the cast cell.
//! Registered ids: 22000.

use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::{EffectArg, EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_map_core::world::spatial::get_round_area_actors;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::{add_args, weapon_element};

/// Circle offsets (`r = 200`, `200·√3` truncated to 346), elements (`None` = the caster's weapon element) and effects.
const CIRCLES: [((i32, i32), Option<Element>, u32); 7] = [
    ((0, 0), None, 5622),
    ((-400, 0), Some(Element::Earth), 5225),
    ((-200, 346), Some(Element::Water), 5613),
    ((200, 346), Some(Element::Holy), 5065),
    ((400, 0), Some(Element::Wind), 5604),
    ((200, -346), Some(Element::Fire), 5307),
    ((-200, -346), Some(Element::Dark), 5619),
];

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Seven radius-300 circles around the cast cell; list k = valid targets of circle k; `magic_attack_6(list k, args k,
/// element k, 1)` in order, the results appended into the arg; then seven SHOW_EFFECTs `{effect k, tile of centre k,
/// actor id 0}` from s. RNG: [`magic_attack_6` draws] per non-empty list, in order.
// every clone starts with its own empty target list, so an empty first circle keeps the target and flag lists in
// step; the result is the concatenation of the per-circle results in order
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let (cx, cy) = (i32::from(pos_x8to16(arg.x, info.width)), i32::from(pos_y8to16(arg.y, info.height)));
    let centres = CIRCLES.map(|((ox, oy), ..)| (cast_i16(ox + cx), cast_i16(oy + cy)));
    let lists: Vec<Vec<ActorKey>> = centres
        .iter()
        .map(|&(x, y)| {
            let l = get_round_area_actors(w, map_id, x, y, 300, false);
            l.into_iter().filter(|&a| check_valid_attack_target(w, s, a)).collect()
        })
        .collect();
    // the clones are made before any attack, each with an own empty list
    let template = SkillArg { affected_actors: Vec::new(), ..arg.partial_clone() };
    let mut clones: Vec<SkillArg> = (1..CIRCLES.len()).map(|_| template.partial_clone()).collect();
    arg.affected_actors.clear();
    arg.init();
    let we = weapon_element(w, s);
    magic_attack_6(w, s, &lists[0], arg, we, 1.0);
    for ((list, (_, el, _)), a) in lists[1..].iter().zip(&CIRCLES[1..]).zip(&mut clones) {
        magic_attack_6(w, s, list, a, el.unwrap_or(we), 1.0);
    }
    for a in &clones {
        add_args(arg, a);
    }
    for (&(x, y), (_, _, effect)) in centres.iter().zip(CIRCLES) {
        let e = EffectArg {
            actor_id: 0,
            effect_id: effect,
            x: pos_x16to8(x, info.width),
            y: pos_y16to8(y, info.height),
            ..Default::default()
        };
        broadcast(w, EventType::ShowEffect, Some(&MapEventArgs::Effect(e)), s, true);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    /// A mob casts at the PC's cell: only circle 1 (weapon element) holds valid targets (PC, partner); one magic
    /// attack.
    #[test]
    fn b1_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        let mut a = arg(&fx, 22000, mob, pc, 1);
        let info = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.info).expect("map");
        (a.x, a.y) = (pos_x16to8(10050, info.width), pos_y16to8(10050, info.height));
        fx.t.step(|w| proc(w, mob, pc, &mut a, 1));
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Magic { element: 0, k: 1.0, .. }), "{t:?}");
        assert!(a.affected_actors.contains(&pc));
        assert_eq!(a.affected_actors.len(), a.hp.len());
    }

    /// An empty first circle still gives a clean combined list.
    #[test]
    fn edge_empty_first_circle() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        let mut a = arg(&fx, 22000, mob, pc, 1);
        let info = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.info).expect("map");
        // centre 400 west of the PC: circle 5 (+400, Wind) holds it, circle 1 is empty
        (a.x, a.y) = (pos_x16to8(10050 - 400, info.width), pos_y16to8(10050, info.height));
        fx.t.step(|w| proc(w, mob, pc, &mut a, 1));
        assert!(a.affected_actors.contains(&pc));
        assert_eq!(a.affected_actors.len(), a.flag.len());
    }
}
