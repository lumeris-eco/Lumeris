//! SummonFreeMob: summons a mob with no master.
//! Registered ids: 9230.

use lumeris_map_core::world::spatial::{get_random_pos_around_actor, spawn_mob};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_id: u32) -> i32 {
    0
}

/// `spawn_mob` at a random position around `s` with move range 0 and no master: no slave entry, no cap.
/// RNG: x in `x-100..=x+100`, then y in `y-100..=y+100`.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8, mob_id: u32) {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let [x, y] = get_random_pos_around_actor(w, s); // x draw, then y draw
    spawn_mob(w, map_id, mob_id, x, y, 0, None);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group01::reg::ROWS;

    /// Fixture: no mob data, so the spawn fails after the two draws.
    #[test]
    fn summon_free_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script([10000, 10100]);
        let e = ROWS.iter().find(|e| e.id == 9230).expect("9230 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 1), 0);
        assert_eq!(fx.rng_args(), [(9950, 10150), (9950, 10150)]);
        assert!(fx.t.w.actor(fx.pc).is_ok_and(|a| a.slaves.is_empty()));
        assert!(fx.trace().is_empty());
    }
}
