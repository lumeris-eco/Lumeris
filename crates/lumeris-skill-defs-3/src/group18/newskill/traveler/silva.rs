//! Silva: Traveler ground skill that shows its effect on everything around the cast cell.
//! Registered ids: 23004.

use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::get_round_area_actors;
use lumeris_skill::kit::{area, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor at the cast cell; `arg.affected_actors` = everything within 500 of the cell (invisible ones
/// and the skill actor included), `init()`; SKILL from the skill actor. RNG: none.
// intentional (client-visible): the skill actor is never deleted; it goes away with the map
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    arg.affected_actors = get_round_area_actors(w, map_id, x, y, 500, true);
    arg.init();
    ground::send_skill(w, actor, arg, true);
}

#[cfg(test)]
mod tests {
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    /// Cast on the PC's cell: the list holds the PC, mob, partner and the Silva actor; nothing is damaged.
    #[test]
    fn silva_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let mut a = arg(&fx, 23004, pc, pc, 1);
        let info = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.info).expect("map");
        (a.x, a.y) = (lumeris_db::global::pos_x16to8(10050, info.width), lumeris_db::global::pos_y16to8(10050, info.height));
        fx.t.step(|w| super::proc(w, pc, pc, &mut a, 1));
        assert_eq!(a.affected_actors.len(), 4);
        assert_eq!(a.hp, [0, 0, 0, 0]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(hp(&fx, pc), 1000);
    }
}
