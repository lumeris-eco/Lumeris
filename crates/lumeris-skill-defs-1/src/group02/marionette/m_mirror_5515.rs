//! Marionette skill 5515: mirror, summons two clones (mob 26160006) next to the target for 60 s.
//! Registered ids: 5515.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::summon::{NULL_SLAVE, delete_slave};
use lumeris_skill::prelude::*;

const CLONE: u32 = 26160006;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the buff "MMirror" on `d` for 60000 ms. RNG: in the start handler.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = default_buff(arg.skill.clone(), "MMirror", 60000, 60000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// Twice: spawns mob 26160006 at the actor's cell offset by `rnd(-1, 1)` in x and y, lifetime 2500, and pushes it to
/// `slaves` (a failed spawn pushes `NULL_SLAVE`). RNG: x, y, spawn 1, then x, y, spawn 2.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    for _ in 0..2 {
        let Ok((map, x, y)) = w.actor(a).map(|x| (x.map_id, x.x, x.y)) else { return };
        let dx = w.rnd(-1, 1); // x offset
        let dy = w.rnd(-1, 1); // y offset
        let m = spawn_mob(w, map, CLONE, x.wrapping_add(cast_i16(dx)), y.wrapping_add(cast_i16(dy)), 2500, Some(a));
        if let Ok(x) = w.actor_mut(a) {
            x.slaves.push(m.unwrap_or(NULL_SLAVE));
        }
    }
}

/// Every slave that is clone mob 26160006 has its tasks and additions cleared and is deleted.
// Deleted clones are removed from `slaves`, and entries that fail to resolve (including `NULL_SLAVE`) are dropped,
// so nothing is deleted twice.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    let Ok(list) = w.actor(a).map(|x| x.slaves.clone()) else { return };
    for k in list {
        match w.resolve(k) {
            Some(m) if m.actor.actor_type() == ActorType::Mob && m.actor.as_mob().is_some_and(|m| m.mob_id() == CLONE) => {
                delete_slave(w, a, k);
            }
            Some(_) => {}
            None => {
                if let Ok(x) = w.actor_mut(a) {
                    x.slaves.retain(|&s| s != k);
                }
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// The fixture has no mob 26160006: both spawns fail and push `NULL_SLAVE`; `rnd(-1, 1)` is drawn 4 times in
    /// x, y, x, y order. The end drops the empty entries and keeps a live non-clone slave.
    #[tokio::test(start_paused = true)]
    async fn m_mirror_trace() {
        let mut fx = SkillFixture::new();
        fx.script([-1, 0, 1, 1]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.slaves.push(mob);
        }
        run(&mut fx, 5515, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MMirror".into(), target: pc, life: 60000 }]);
        assert_eq!(fx.rng_args(), [(-1, 1); 4]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.slaves.clone()), Ok(vec![mob, NULL_SLAVE, NULL_SLAVE]));
        fx.t.advance(60_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.slaves.clone()), Ok(vec![mob]));
        assert!(fx.t.w.resolve(mob).is_some());
        fx.check_clean("5515");
    }
}
