//! SumMobCastSkill: a mob summons a helper that casts a follow-up skill.
//! Registered ids: 9129, 9131, 9133, 9140, 9141, 9142, 9191, 9208.

use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::area;
use lumeris_skill::mob_ai::cast::cast_skill;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_id: u32, _next_skill: &'static [(u32, i32)]) -> i32 {
    0
}

/// Spawns the mob at the ground cell (move range 50, master `s`), picks the follow-up skill, has the mob's AI cast
/// it at level 1 on the caster, then pushes the mob to the caster's slave list.
/// RNG: first `0..=total` (always, even with one entry), then [`cast_skill`].
// a failed spawn (master at the slave cap) returns before the first draw
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, mob_id: u32, next_skill: &'static [(u32, i32)]) {
    let Some((map_id, id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.actor_id.0, a.actor.x, a.actor.y)) else { return };
    let Some((gx, gy)) = area::ground(w, s, arg) else { return };
    let Some(m) = spawn_mob(w, map_id, mob_id, gx, gy, 50, Some(s)) else { return };
    let total = next_skill.iter().fold(0i32, |t, p| t.wrapping_add(p.1));
    let rate = w.rnd(0, total); // first draw
    cast_skill(w, m, pick(next_skill, rate), 1, id, x, y);
    if let Ok(a) = w.actor_mut(s) {
        a.slaves.push(m);
    }
}

/// The pick loop walks the whole list (list order) and every entry whose running total exceeds `rate` overwrites
/// the pick, so the last entry wins unless the inclusive draw hit the total exactly: then none, and `cast_skill`
/// with id 0 finds no skill.
// intentional: the loop never breaks, so the last entry always wins (gameplay)
fn pick(next: &[(u32, i32)], rate: i32) -> u32 {
    let mut total = 0i32;
    let mut id = 0;
    for &(k, v) in next {
        total = total.wrapping_add(v);
        if total > rate {
            id = k;
        }
    }
    id
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// Fixture: no mob data, so `spawn_mob` returns `None`: nothing is drawn, cast or added.
    #[test]
    fn sum_mob_cast_skill_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 9191).expect("9191 registered");
        let mob = fx.mob;
        assert_eq!(fx.cast(e, mob, fx.pc, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.slaves.is_empty()));
        assert!(fx.trace().is_empty());
    }

    /// A failed spawn returns before the draw (the strict RNG would panic on a draw).
    #[test]
    fn sum_mob_cast_skill_null_spawn_skips_draw() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 9129).expect("9129 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 1), 0);
        assert!(fx.rng_args().is_empty());
    }

    /// The loop never breaks, so 9191 (9192:90 / 9193:10) always casts 9193; a draw of exactly 100 picks nothing.
    #[test]
    fn sum_mob_cast_skill_last_entry_always_wins() {
        const WILLOW: [(u32, i32); 2] = [(9192, 90), (9193, 10)];
        for rate in [0, 50, 89, 90, 99] {
            assert_eq!(pick(&WILLOW, rate), 9193, "rate {rate}");
        }
        assert_eq!(pick(&WILLOW, 100), 0);
        assert_eq!(pick(&[(9130, 100)], 0), 9130);
    }
}
