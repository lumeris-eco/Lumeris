//! Marionest skills 3334, 3336, 3338, 3340: summon a puppet mob next to the caster.
//! Registered ids: 3334, 3336, 3338, 3340.

use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::summon::NULL_SLAVE;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_id: u32, _next_skill_id: u32) -> i32 {
    0
}

/// Spawns `mob_id` at `(s.x + rnd(1, 10), s.y + rnd(1, 10))` (raw 16-bit offsets) with the caster as master, pushes
/// it onto the caster's slaves (a failed spawn pushes `NULL_SLAVE`), and auto-casts `next_skill_id` at `lv` after
/// 500 ms. RNG: `rnd(1, 10)` for x, then `rnd(1, 10)` for y.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, mob_id: u32, next_skill_id: u32) {
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let x = cast_i16(i32::from(x) + w.rnd(1, 10));
    let y = cast_i16(i32::from(y) + w.rnd(1, 10));
    let mob = spawn_mob(w, map_id, mob_id, x, y, 50, Some(s)).unwrap_or(NULL_SLAVE);
    if let Ok(a) = w.actor_mut(s) {
        a.slaves.push(mob);
    }
    arg.auto_cast.push(create_auto_cast_info(next_skill_id, lv, 500, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// 3336 → mob 26100009, follow-up 3337. The fixture has no mob rows: `NULL_SLAVE` is kept in the slave list.
    #[test]
    fn sum_mario_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([1, 10]);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(3336));
        let mut arg = fx.arg(3336, 2, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        assert_eq!(fx.rng_args(), [(1, 10), (1, 10)]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.slaves.clone()), Ok(vec![NULL_SLAVE]));
        let ac: Vec<_> = arg.auto_cast.iter().map(|i| (i.skill_id, i.level, i.delay)).collect();
        assert_eq!(ac, [(3337, 2, 500)]);
        fx.check_clean("3336");
    }
}
