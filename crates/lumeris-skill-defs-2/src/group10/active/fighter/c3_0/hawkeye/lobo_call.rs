//! Hawkeye skill 2531: Lobo Call, summons a wolf that follows the caster.
//! Registered ids: 2531.

use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::area;
use lumeris_skill::mob_ai::obj;
use lumeris_skill::prelude::*;

const LOBO: u32 = 10130000;
/// security: at most this many live Lobos per caster and map, so repeated casts cannot flood a map with mobs.
const MAX_LOBOS: usize = 3;

/// The caster's live Lobos on `map_id`.
fn lobos(w: &World, s: ActorKey, map_id: u32) -> usize {
    let Some(m) = w.maps.get(&map_id) else { return 0 };
    m.actors_by_id
        .values()
        .filter(|&&k| {
            obj(w, k).is_some_and(|o| o.st.master == Some(s))
                && w.resolve(k).is_some_and(|a| a.actor.hp > 0 && a.actor.as_mob().and_then(|m| m.base_data.as_ref()).is_some_and(|d| d.id == LOBO))
        })
        .count()
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Spawns mob 10130000 on the ground cell (move range 2500, master = the caster) unless the cap is reached, then sets
/// `max_hp = hp = 1500 + 1500 * lv` and atk 550..650 after the spawn broadcast; no HP update is sent.
/// RNG: [`spawn_mob` draws].
// a non-PC caster spawns nothing; a failed spawn (unknown mob id) does nothing more
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(pc) = w.pc(s) else { return };
    let map_id = pc.map_id;
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    if lobos(w, s, map_id) >= MAX_LOBOS {
        return;
    }
    let Some(lobo) = spawn_mob(w, map_id, LOBO, x, y, 2500, Some(s)) else { return };
    if let Ok(a) = w.actor_mut(lobo) {
        a.max_hp = 1500 + 1500 * u32::from(lv);
        a.hp = a.max_hp;
        let st = &mut a.status;
        (st.min_atk1, st.min_atk2, st.min_atk3) = (550, 550, 550);
        (st.max_atk1, st.max_atk2, st.max_atk3) = (650, 650, 650);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::run;

    /// The fixture has no mob data: the spawn fails and nothing else happens (no panic).
    #[test]
    fn lobo_call_unknown_mob_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 2531, 1, pc, pc);
        assert!(fx.trace().is_empty());
    }

    #[test]
    fn lobo_call_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        run(&mut fx, 2531, 1, mob, mob);
        assert!(fx.trace().is_empty());
    }
}
