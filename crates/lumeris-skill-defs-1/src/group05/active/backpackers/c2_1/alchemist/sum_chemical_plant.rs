//! Alchemist skill 3343: summons a chemical plant next to the target; 3344 follows up.
//! Registered ids: 3343.

use lumeris_map_core::combat::numcast::{cast_i16, cast_u16_f64};
use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::summon;
use lumeris_skill::prelude::*;

/// The plant's `MobData` id; the 3344 follow-up (`sum_chemical_plant2`) uses it to find the plant among the
/// caster's slaves.
pub(crate) const PLANT_MOB: u32 = 10580004;

/// The caster's plant slaves (spawned from [`PLANT_MOB`]).
pub(crate) fn stale_plants(w: &World, s: ActorKey) -> Vec<ActorKey> {
    let slaves = w.resolve(s).map(|a| a.actor.slaves.clone()).unwrap_or_default();
    slaves
        .into_iter()
        .filter(|&k| w.resolve(k).and_then(|m| m.actor.as_mob()).and_then(|m| m.base_data.as_ref()).is_some_and(|b| b.id == PLANT_MOB))
        .collect()
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Spawns mob 10580004 at `d.x + rnd(1, 10)`, `d.y + rnd(1, 10)` for 2500 ms as the caster's slave; the plant's
/// atk/hit are `s.<stat> * 0.16 * lv` in f64, cast to u16 (3344 does not use them); then queues the auto-cast
/// `{3344, lv, 0}`. RNG: `rnd(1, 10)` dx → `rnd(1, 10)` dy → [`spawn_mob` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some((dx0, dy0)) = w.resolve(d).map(|a| (a.actor.x, a.actor.y)) else { return };
    let Some(caster_map) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    // security: only 3344 deletes the plant, so one whose 3344 auto-cast was cancelled would stay forever; the
    // caster's stale plants go before a new one
    for p in stale_plants(w, s) {
        summon::delete_slave(w, s, p);
    }
    // dx, then dy
    let x = cast_i16(i32::from(dx0) + w.rnd(1, 10));
    let y = cast_i16(i32::from(dy0) + w.rnd(1, 10));
    // a failed spawn (slave cap, unknown mob) leaves no plant and no follow-up
    let Some(mob) = spawn_mob(w, caster_map, PLANT_MOB, x, y, 2500, Some(s)) else { return };
    let Some(st) = w.resolve(s).map(|a| a.actor.status.clone()) else { return };
    // evaluation order: (stat * 0.16) * level, in f64
    let f = |v: u16| cast_u16_f64(f64::from(v) * 0.16 * f64::from(lv));
    if let Ok(m) = w.actor_mut(mob) {
        let ms = &mut m.status;
        (ms.max_atk1, ms.max_atk2, ms.max_atk3) = (f(st.max_atk1), f(st.max_atk2), f(st.max_atk3));
        (ms.min_atk1, ms.min_atk2, ms.min_atk3) = (f(st.min_atk1), f(st.min_atk2), f(st.min_atk3));
        (ms.hit_melee, ms.hit_ranged) = (f(st.hit_melee), f(st.hit_ranged));
    }
    if let Ok(a) = w.actor_mut(s) {
        a.slaves.push(mob);
    }
    arg.auto_cast.push(create_auto_cast_info(3344, lv, 0, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: dx, dy drawn first (1..10, both ends inclusive); the fixture data has no plant mob, so the spawn fails
    /// and nothing follows (no slave, no auto-cast).
    #[test]
    fn sum_chemical_plant_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([3, 9]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, a) = cast(&mut fx, 3343, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(fx.rng_args(), [(1, 10), (1, 10)]);
        assert!(a.auto_cast.is_empty());
        assert!(fx.t.w.actor(pc).is_ok_and(|p| p.slaves.is_empty()));
        fx.check_clean("3343 lv1");
    }
}
