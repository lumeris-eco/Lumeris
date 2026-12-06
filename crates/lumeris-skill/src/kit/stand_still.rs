//! The stand-still `DefaultBuff`: the start handler saves the holder's position in two variables, the periodic
//! update compares it and the
//! buff ends itself when the holder moved. The skill file keeps its own extra statements (SP drain, var removal,
//! packets). RNG: none.

use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::world::World;

/// Saves the holder's x and y in the variables `kx` and `ky` (through `set_var`, which keeps an existing entry's
/// place).
pub fn save_pos(w: &World, a: ActorKey, c: &mut AdditionCore, kx: &str, ky: &str) {
    let Some((x, y)) = w.resolve(a).map(|m| (m.actor.x, m.actor.y)) else { return };
    c.set_var(kx, i32::from(x));
    c.set_var(ky, i32::from(y));
}

/// True when the holder's x or y differs from the saved values (read as i16); a gone holder counts as moved.
pub fn moved(w: &World, a: ActorKey, c: &AdditionCore, kx: &str, ky: &str) -> bool {
    w.resolve(a).is_none_or(|m| m.actor.x != cast_i16(c.var(kx)) || m.actor.y != cast_i16(c.var(ky)))
}

/// Ends the running buff and removes it from the holder, from inside the buff's own
/// update (`c` is the running buff, `end` its end handler): the end runs at the call, before the update's later
/// statements (a held object's plain `end_and_remove` would run it afterwards).
pub fn end_self(w: &mut World, a: ActorKey, c: &mut AdditionCore, end: impl FnOnce(&mut World, ActorKey, &mut AdditionCore)) {
    additions::end_self(w, a, c, end);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::FnBehavior;
    use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};

    use super::*;
    use crate::kit::default_buff;

    fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        save_pos(w, a, c, "Save_X", "Save_Y");
    }
    fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if let Ok(x) = w.actor_mut(a) {
            x.hp += 1;
        }
    }
    /// The update shape of the tortoise posture skill.
    fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if moved(w, a, c, "Save_X", "Save_Y") {
            end_self(w, a, c, end);
        }
    }

    #[test]
    fn ends_itself_after_a_move() {
        let mut t = TestWorld::new();
        t.w.rng_test = lumeris_map_core::world::rng::RngTest::strict([]);
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, -10050);
        let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
        additions::apply(&mut t.w, pc, default_buff(None, "Posture", 100000, 1000, beh));
        let mut c = AdditionCore::new("Posture", additions::BaseKind::Buff, None, 100000, 1000);
        start(&mut t.w, pc, &mut c);
        assert_eq!((c.var("Save_X"), c.var("Save_Y")), (10050, -10050));
        update(&mut t.w, pc, &mut c);
        assert!(additions::has(&t.w, pc, "Posture"), "standing still keeps it");
        if let Ok(a) = t.w.actor_mut(pc) {
            a.y = -10049;
        }
        let hp = t.w.actor(pc).map(|a| a.hp);
        update(&mut t.w, pc, &mut c);
        assert!(!additions::has(&t.w, pc, "Posture"));
        assert_eq!(t.w.actor(pc).map(|a| a.hp), hp.map(|h| h + 1), "the end handler ran");
        assert!(t.w.rng_test.log.is_empty());
    }

    /// The tortoise posture shape: the statement after `end_self` sees the end already run.
    fn update_then(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if moved(w, a, c, "Save_X", "Save_Y") {
            end_self(w, a, c, end);
            if let Ok(x) = w.actor_mut(a) {
                x.mp = x.hp;
            }
        }
    }

    /// Through the real addition timer (the object is held during its update): the end runs inline.
    #[tokio::test(start_paused = true)]
    async fn end_runs_before_the_update_tail() {
        let mut t = TestWorld::new();
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        if let Ok(a) = t.w.actor_mut(pc) {
            (a.hp, a.mp) = (10, 0);
        }
        let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update_then), ..Default::default() };
        additions::apply(&mut t.w, pc, default_buff(None, "Posture", 100000, 1000, beh));
        if let Ok(a) = t.w.actor_mut(pc) {
            a.x = 10150;
        }
        t.advance(1000).await;
        assert!(!additions::has(&t.w, pc, "Posture"));
        assert_eq!(t.w.actor(pc).map(|a| (a.hp, a.mp)), Ok((11, 11)), "the end ran once, before the tail");
    }
}
