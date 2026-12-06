//! Command skill 2408: summons mobs that serve the caster for 10 s.
//! Registered ids: 2408.

use std::any::Any;

use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, clear_task_addition, concrete::default_buff};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Spawns each mob id of the level (lv 1 60023400, lv 2 60091550, lv 3 both) at a random offset from the caster
/// (move range 2500, master `s`); the 10 s "SumCommand" buff (`SumCommandBuff`) on the caster despawns them.
/// RNG: per id `rnd(-100, 100)` for x, then `rnd(-100, 100)` for y.
// A failed spawn is skipped, and the buff goes on the caster, whose summons it removes.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let ids: &[u32] = match lv {
        1 => &[60023400],
        2 => &[60091550],
        3 => &[60023400, 60091550],
        _ => &[],
    };
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, i32::from(a.actor.x), i32::from(a.actor.y))) else {
        return;
    };
    let mut mobs = Vec::new();
    for &id in ids {
        let mx = cast_i16(x + w.rnd(-100, 100));
        let my = cast_i16(y + w.rnd(-100, 100));
        mobs.extend(spawn_mob(w, map_id, id, mx, my, 2500, Some(s)));
    }
    let mut b = default_buff(arg.skill.clone(), "SumCommand", 10000);
    b.beh.push(Box::new(SumCommandBuff { mobs }));
    additions::apply(w, s, b);
}

/// Holds the summoned mobs until the buff ends.
struct SumCommandBuff {
    mobs: Vec<ActorKey>,
}

impl Behavior for SumCommandBuff {
    /// Each summon loses its additions and leaves the map.
    fn end(&mut self, w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {
        for &m in &self.mobs {
            clear_task_addition(w, m);
            delete_actor(w, m);
            drop_actor(w, m);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 3: x then y per id (four draws); the buff sits on the caster, not on `d`; after 10 s it is gone.
    #[tokio::test(start_paused = true)]
    async fn sum_command_lv3_buff_on_caster() {
        let mut fx = SkillFixture::new();
        fx.script([-100, 100, 50, -50]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(entry(2408), pc, mob, 3), 0);
        assert_eq!(fx.rng_args(), [(-100, 100); 4]);
        assert!(fx.trace().contains(&Tr::Apply { name: "SumCommand".into(), target: pc, life: 10000 }));
        fx.t.advance(10_001).await;
        assert!(!lumeris_map_core::combat::additions::has(&fx.t.w, pc, "SumCommand"));
    }
}
