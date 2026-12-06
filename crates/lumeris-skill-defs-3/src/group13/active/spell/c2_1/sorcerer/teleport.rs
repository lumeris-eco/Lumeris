//! Teleport (Sorcerer): moves the caster to a walkable cell, with a 5 s recast lock.
//! Registered ids: 3253.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_map_core::world::movement::teleport_actor;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

/// The cast cell is on the caster's map and walkable.
fn walkable(w: &World, s: ActorKey, arg: &SkillArg) -> bool {
    w.resolve(s)
        .and_then(|a| w.maps.get(&a.actor.map_id))
        .and_then(|m| m.info.walkable_at(arg.x, arg.y))
        .is_some_and(|c| c != 0)
}

/// -30 while the caster holds "Teleport"; -6 when the cast cell is not walkable.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Teleport") {
        return -30;
    }
    // security: the client chooses the cell, so walls and blocked tiles are refused
    if !walkable(w, s, arg) {
        return -6;
    }
    0
}

/// Teleports the caster to the cast cell, puts the "Teleport" buff for 5000 ms on it (no handlers: a recast
/// marker) and show-effect 4011. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // security: the cell is checked again here, since some cast paths skip `try_cast`
    if !walkable(w, s, arg) {
        return;
    }
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    teleport_actor(w, s, x, y);
    // security: the recast lock goes on the caster, so naming another actor as target cannot skip it
    additions::apply(w, s, default_buff(arg.skill.clone(), "Teleport", 5000, 5000, FnBehavior::default()));
    send_effect(w, s, 4011);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// The PC jumps to cell (230, 27); the 5000 ms marker blocks a second cast with -30.
    #[tokio::test(start_paused = true)]
    async fn teleport_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (r, _) = cast_with(&mut fx, 3253, pc, pc, 1, |a| (a.x, a.y) = (230, 27));
        assert_eq!(r, 0);
        assert!(fx.trace().contains(&apply("Teleport", pc, 5000)));
        assert!(fx.rng_args().is_empty());
        let x = fx.t.w.actor(pc).map(|a| a.x).ok();
        assert_eq!(x, Some(lumeris_db::global::pos_x8to16(230, 256)));
        assert_eq!(cast_at_pc(&mut fx, 3253, pc, pc, 1).0, -30);
        fx.t.advance(5_001).await;
        assert_eq!(cast_at_pc(&mut fx, 3253, pc, pc, 1).0, 0);
        fx.check_clean("3253");
    }

    /// security: a blocked cell is refused (`try_cast` -6, `proc` does nothing).
    #[test]
    fn teleport_refuses_blocked_cell() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let map = fx.t.w.actor(pc).map(|a| a.map_id).unwrap_or_default();
        if let Some(m) = fx.t.w.maps.get_mut(&map) {
            let mut info = m.info.clone();
            let mut wk = info.walkable.to_vec();
            wk.iter_mut().for_each(|c| *c = 0);
            info.walkable = wk.into();
            m.info = Box::leak(Box::new(info));
        }
        let before = fx.t.w.actor(pc).map(|a| (a.x, a.y)).ok();
        assert_eq!(cast_at_pc(&mut fx, 3253, pc, pc, 1).0, -6);
        proc_only(&mut fx, 3253, pc, pc, 1);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)).ok(), before);
        assert!(fx.trace().is_empty());
    }

    /// security: naming a mob as the target still locks the caster, not the mob.
    #[test]
    fn teleport_lock_lands_on_caster() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, _) = cast_with(&mut fx, 3253, pc, mob, 1, |a| (a.x, a.y) = (230, 27));
        assert_eq!(r, 0);
        assert!(fx.trace().contains(&apply("Teleport", pc, 5000)));
        assert_eq!(cast_with(&mut fx, 3253, pc, mob, 1, |a| (a.x, a.y) = (230, 27)).0, -30);
    }
}
