//! Event skill 10501: master's protection (buff on a pupil).
//! Registered ids: 10501.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::events::EventType;
use lumeris_map_core::pc::info::send_player_info;
use lumeris_map_core::status_calc::calc_status;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

const NAME: &str = "MasterProtection";
const LIFETIME: i32 = 600000;

/// Returns -16 unless the target is one of the caster's pupils, -30 when it already has the buff.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let Some(target) = d.and_then(|d| w.pc(d).ok()) else { return -16 };
    let char_id = target.char_id.0;
    if !w.pc(s).is_ok_and(|pc| pc.pupilins.contains(&char_id)) {
        return -16;
    }
    if d.is_some_and(|d| additions::has(w, d, NAME)) { -30 } else { 0 }
}

/// A PC caster pays 10% of its max MP and SP (floor 0), then the target PC gets the 600 s buff. The x1.5 itself is
/// applied in the status calculation (`calc_status`). RNG: none.
// intentional: dropping the entry with `additions::remove_only` leaves the flag set; the still-running timer runs the
// end handler at the scheduled expiry, and the client shows the buff until then.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(d).is_err() || additions::has(w, d, NAME) {
        return;
    }
    if let Ok(caster) = w.pc_mut(s) {
        let mp_cost = cast_u32_f32(caster.max_mp as f32 * 0.1f32);
        let sp_cost = cast_u32_f32(caster.max_sp as f32 * 0.1f32);
        caster.mp = caster.mp.saturating_sub(mp_cost);
        caster.sp = caster.sp.saturating_sub(sp_cost);
        if let Some(sid) = w.session_of(s) {
            send_player_info(w, sid);
        }
    }
    let b = default_buff(arg.skill.clone(), NAME, LIFETIME, LIFETIME, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

fn set(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::MasterProtection, on);
    }
    if w.pc(a).is_ok() {
        calc_status(w, a);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Sets the flag and recalculates the status.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, true);
}

/// Clears the flag and recalculates the status.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, false);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 10501).expect("10501 registered")
    }

    fn pupil(fx: &mut SkillFixture) -> ActorKey {
        let (_, p) = fx.t.add_pc(FIXTURE_MAP, 10050, 10150);
        let cid = fx.t.w.pc(p).map(|p| p.char_id.0).unwrap_or_default();
        if let Ok(m) = fx.t.w.pc_mut(fx.pc) {
            m.pupilins.push(cid);
            (m.max_mp, m.mp, m.max_sp, m.sp) = (105, 50, 30, 2);
        }
        p
    }

    /// Master pays `(105 * 0.1) as u32` = 10 MP and `(30 * 0.1) as u32` = 3 SP (floor 0); the pupil gets the
    /// 600 s buff.
    #[tokio::test(start_paused = true)]
    async fn master_protection_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let p = pupil(&mut fx);
        let (pc, e) = (fx.pc, entry());
        assert_eq!(fx.cast(e, pc, p, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: NAME.into(), target: p, life: 600000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.pc(pc).map(|m| (m.mp, m.sp)), Ok((40, 0)));
        assert!(fx.t.w.actor(p).is_ok_and(|a| a.buff.test(BuffFlag::MasterProtection)));
        fx.t.advance(600_001).await;
        assert!(!fx.t.w.actor(p).is_ok_and(|a| a.buff.test(BuffFlag::MasterProtection)));
        fx.check_clean("10501");
    }

    #[test]
    fn master_protection_try_cast_codes() {
        let mut fx = SkillFixture::new();
        let (pc, mob, e) = (fx.pc, fx.mob, entry());
        let mut arg = SkillArg::default();
        assert_eq!((e.try_cast)(fx.w(), pc, None, &mut arg), -16);
        assert_eq!((e.try_cast)(fx.w(), pc, Some(mob), &mut arg), -16);
        let (_, stranger) = fx.t.add_pc(FIXTURE_MAP, 10150, 10150);
        assert_eq!((e.try_cast)(fx.w(), pc, Some(stranger), &mut arg), -16);
        let p = pupil(&mut fx);
        assert_eq!((e.try_cast)(fx.w(), pc, Some(p), &mut arg), 0);
        fx.cast(e, pc, p, 1);
        assert_eq!((e.try_cast)(fx.w(), pc, Some(p), &mut arg), -30);
    }

    /// `remove_only` drops the entry; the flag stays until the scheduled expiry.
    #[tokio::test(start_paused = true)]
    async fn master_protection_bond_break_keeps_flag_until_expiry() {
        let mut fx = SkillFixture::new();
        let p = pupil(&mut fx);
        let (pc, e) = (fx.pc, entry());
        fx.cast(e, pc, p, 1);
        additions::remove_only(fx.w(), p, NAME);
        assert!(!additions::has(&fx.t.w, p, NAME));
        assert!(fx.t.w.actor(p).is_ok_and(|a| a.buff.test(BuffFlag::MasterProtection)));
        fx.t.advance(600_001).await;
        assert!(!fx.t.w.actor(p).is_ok_and(|a| a.buff.test(BuffFlag::MasterProtection)));
    }
}
