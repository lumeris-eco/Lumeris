//! Breeder skill 2444: Pet Delay Cancel, an attack speed buff on the pet.
//! Registered ids: 2444.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_pet;
use lumeris_skill::kit::common::{bc_to, set_flag};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// With a pet, puts the default buff "PetDelayCancel" on the pet for 20000 ms.
/// RNG: none.
// the buff is stored on the pet, where its handlers run, so a second cast replaces it
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(p) = get_pet(w, s) else { return };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, p, default_buff(arg.skill.clone(), "PetDelayCancel", 20000, 20000, beh));
}

/// `aspd_skill_perc += 1.5`; raises DelayCancel and broadcasts BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.aspd_skill_perc += 1.5;
    }
    set_flag(w, a, BuffFlag::DelayCancel, true);
    bc_to(w, a, true);
}

/// `aspd_skill_perc - 2.5` when above 2.5, else 0; clears DelayCancel and broadcasts BUFF_CHANGE.
// intentional: the +1.5 / -2.5 mismatch stays (it clamps at 0)
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        let v = &mut x.status.aspd_skill_perc;
        *v = if *v > 2.5 { *v - 2.5 } else { 0.0 };
    }
    set_flag(w, a, BuffFlag::DelayCancel, false);
    bc_to(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobData;

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// The buff sits on the pet: +1.5 aspd, the flag; at the end the clamp gives 0.
    #[tokio::test(start_paused = true)]
    async fn pet_delay_cancel_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let p = pet(&mut fx, MobData::default());
        assert_eq!(cast(&mut fx, 2444, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PetDelayCancel".into(), target: p, life: 20000 }]);
        assert!(additions::has(&fx.t.w, p, "PetDelayCancel"));
        assert!(!additions::has(&fx.t.w, mob, "PetDelayCancel"));
        assert_eq!(fx.t.w.actor(p).map(|a| a.status.aspd_skill_perc), Ok(1.5));
        assert!(flag(&fx, p, BuffFlag::DelayCancel));
        fx.t.advance(20_001).await;
        assert_eq!(fx.t.w.actor(p).map(|a| a.status.aspd_skill_perc), Ok(0.0));
        assert!(!flag(&fx, p, BuffFlag::DelayCancel));
    }

    /// The buff is stored on the pet, where its handlers run: a recast after natural expiry starts a fresh buff
    /// there and runs no stale end (no extra pet BUFF_CHANGE).
    #[tokio::test(start_paused = true)]
    async fn pet_delay_cancel_stored_on_pet() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let p = pet(&mut fx, MobData::default());
        proc_only(&mut fx, 2444, pc, pc, 1);
        assert!(!additions::has(&fx.t.w, pc, "PetDelayCancel"));
        fx.t.advance(20_001).await;
        assert!(!additions::has(&fx.t.w, p, "PetDelayCancel"));
        fx.trace();
        proc_only(&mut fx, 2444, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PetDelayCancel".into(), target: p, life: 20000 }]);
        assert_eq!(fx.t.w.actor(p).map(|a| a.status.aspd_skill_perc), Ok(1.5));
    }
}
