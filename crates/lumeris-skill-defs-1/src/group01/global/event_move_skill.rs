//! Event move: pulls the event mob 14110000 to the caster.
//! Registered ids: 1602.

use lumeris_db::actor::Actor;
use lumeris_map_core::combat::skill_util::attract_mob;
use lumeris_map_core::world::actors::current_key;
use lumeris_map_core::world::map_change::send_actor_to_map;
use lumeris_map_core::world::visibility::on_actor_visibility_change;
use lumeris_skill::prelude::*;

const TARGET_MOB: u32 = 14110000;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The first mob 14110000 of the caster's map (map order) is attracted (hate 1000) and moved to the caster's
/// position, then made visible. RNG: none.
// a caster that is not a PC only attracts the mob; nothing moves
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(map) = w.maps.get(&map_id) else { return };
    let found = map.actors_by_id.values().copied().find(|&k| {
        w.resolve(k).is_some_and(|a| matches!(&a.actor, Actor::Mob(m) if m.base_data.as_ref().is_some_and(|b| b.id == TARGET_MOB)))
    });
    let Some(m) = found else { return };
    attract_mob(w, s, m, 1000);
    if w.pc(s).is_err() {
        return;
    }
    send_actor_to_map(w, m, map_id, x, y, false);
    let Some(m) = current_key(w, m) else { return };
    if let Ok(a) = w.actor_mut(m) {
        a.invisible = false;
    }
    on_actor_visibility_change(w, m);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group01::reg::ROWS;

    /// The fixture mob has no base data, so it is not the event mob: nothing moves.
    #[test]
    fn event_move_skill_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 1602).expect("1602 registered");
        let mob = fx.mob;
        let before = fx.t.w.actor(mob).map(|a| (a.x, a.y));
        assert_eq!(fx.cast(e, fx.pc, mob, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
        assert_eq!(fx.t.w.actor(mob).map(|a| (a.x, a.y)), before);
    }
}
