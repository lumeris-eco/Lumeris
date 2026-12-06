//! Event skill 9151: "I love you" summon.
//! Registered ids: 9151.

use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::area;
use lumeris_skill::mob_ai::cast::cast_skill;
use lumeris_skill::prelude::*;

const MOBS: [u32; 3] = [19010025, 19010026, 19010027];
const SKILLS: [u32; 3] = [9152, 9153, 9154];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Picks one of three mobs, spawns it at the ground cell (move range 50, master = caster) and has its AI cast the
/// matching full-heal skill (9152-9154) at level 1 on the caster.
/// RNG: one `rnd(0, 2)` draw (inclusive, so all three are reachable), then [`cast_skill`].
// When the spawn is refused (master at the slave cap) nothing is cast.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((map_id, id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.actor_id.0, a.actor.x, a.actor.y)) else { return };
    let Some((gx, gy)) = area::ground(w, s, arg) else { return };
    let i = usize::try_from(w.rnd(0, 2)).unwrap_or(0).min(2); // the one draw
    let Some(m) = spawn_mob(w, map_id, MOBS[i], gx, gy, 50, Some(s)) else { return };
    cast_skill(w, m, SKILLS[i], 1, id, x, y);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group01::reg::ROWS;

    /// The fixture has no mob data, so the spawn fails after the one draw: nothing else happens.
    #[test]
    fn i_love_you_trace() {
        let mut fx = SkillFixture::new();
        fx.script([2]);
        let e = ROWS.iter().find(|e| e.id == 9151).expect("9151 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 1), 0);
        assert_eq!(fx.rng_args(), [(0, 2)]);
        assert!(fx.trace().is_empty());
    }
}
