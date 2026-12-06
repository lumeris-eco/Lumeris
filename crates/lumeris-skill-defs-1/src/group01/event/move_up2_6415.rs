//! Event skill 6415: move up 2.
//! Holds the body shared by the move-up skills (6415, 6428, 9219, 6451) and the generic speed-up skill
//! (parameters: name, speed, flag).
//! Registered ids: 6415.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_map_core::combat::numcast::cast_u16;
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The 90 s "MoveUp2" buff on the possession host, or on the caster itself. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    move_up(w, s, arg, "MoveUp2", start, end);
}

/// Speed +90, `BuffFlag::Ignition`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_start(w, a, c, "MoveUp2_Speed", 90, Some(BuffFlag::Ignition));
}

/// Takes the speed and flags back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_end(w, a, c, "MoveUp2_Speed", Some(BuffFlag::Ignition));
}

/// The shared body: `get_possessed_actor(s)` gets the buff `name` for 90000 ms.
// Only a PC caster applies anything; a mob or other non-PC caster is a no-op.
pub(crate) fn move_up(w: &mut World, s: ActorKey, arg: &SkillArg, name: &str, start: BehFn, end: BehFn) {
    if w.pc(s).is_err() {
        return;
    }
    let d = get_possessed_actor(w, s);
    let b = default_buff(arg.skill.clone(), name, 90000, 90000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// The shared start: stores `speed` under `key`, adds it to `speed_skill`, sets the class flag and `MoveSpeedUp`,
/// then broadcasts BUFF_CHANGE.
// intentional: other move-up buffs are not cleared first, so different move-up buffs stack their speed, and ending one
// clears `MoveSpeedUp` while the other is still running.
pub(crate) fn move_up_start(w: &mut World, a: ActorKey, c: &mut AdditionCore, key: &str, speed: u16, flag: Option<BuffFlag>) {
    c.set_var(key, i32::from(speed));
    let Ok(x) = w.actor_mut(a) else { return };
    x.status.speed_skill = x.status.speed_skill.wrapping_add(i32::from(speed));
    if let Some(f) = flag {
        x.buff.set(f, true);
    }
    x.buff.set(BuffFlag::MoveSpeedUp, true);
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// The shared end: `speed_skill -= key value as u16`, both flags off, BUFF_CHANGE.
pub(crate) fn move_up_end(w: &mut World, a: ActorKey, c: &mut AdditionCore, key: &str, flag: Option<BuffFlag>) {
    let v = cast_u16(c.var(key));
    let Ok(x) = w.actor_mut(a) else { return };
    x.status.speed_skill = x.status.speed_skill.wrapping_sub(i32::from(v));
    if let Some(f) = flag {
        x.buff.set(f, false);
    }
    x.buff.set(BuffFlag::MoveSpeedUp, false);
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn flags(fx: &SkillFixture, k: ActorKey, f: Option<BuffFlag>) -> (bool, bool) {
        let a = fx.t.w.actor(k);
        (a.is_ok_and(|a| f.is_none_or(|f| a.buff.test(f))), a.is_ok_and(|a| a.buff.test(BuffFlag::MoveSpeedUp)))
    }

    /// Casts `id` on the PC: `name` for 90 s, speed +`speed`, the flags; all reverted at the end. A mob caster
    /// applies nothing.
    pub(crate) async fn check(id: u32, name: &str, speed: i32, flag: Option<BuffFlag>) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == id).expect("registered");
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        assert_eq!(fx.cast(e, pc, mob, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 90000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.speed_skill), Ok(speed));
        assert_eq!(flags(&fx, pc, flag), (true, true));
        fx.t.advance(90_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.speed_skill), Ok(0));
        assert!(!flags(&fx, pc, flag).1);
        let mut arg = SkillArg::default();
        fx.t.step(|w| (e.proc)(w, partner, partner, &mut arg, 1));
        assert!(fx.trace().is_empty(), "a non-PC caster is a no-op");
        fx.check_clean(name);
    }

    #[tokio::test(start_paused = true)]
    async fn move_up2_trace() {
        check(6415, "MoveUp2", 90, Some(BuffFlag::Ignition)).await;
    }

    /// Two move-up buffs stack; ending one clears `MoveSpeedUp`.
    #[tokio::test(start_paused = true)]
    async fn move_up_buffs_stack() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let find = |id| ROWS.iter().find(|e| e.id == id).expect("registered");
        fx.cast(find(6415), pc, pc, 1);
        fx.t.advance(10_000).await;
        fx.cast(find(6451), pc, pc, 1);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.speed_skill), Ok(250));
        fx.t.advance(80_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.speed_skill), Ok(160));
        assert_eq!(flags(&fx, pc, Some(BuffFlag::IgnitionViolet)), (true, false));
    }

    /// A mob caster applies nothing.
    #[test]
    fn move_up_mob_caster_is_noop() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        for id in [6415, 6428, 6451, 9219, 2070] {
            let e = ROWS.iter().find(|e| e.id == id).expect("registered");
            assert_eq!(fx.cast(e, mob, mob, 1), 0);
        }
        assert!(fx.trace().is_empty());
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.speed_skill), Ok(0));
    }
}
