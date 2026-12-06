//! Relaxation: an area buff that raises HP/MP/SP regeneration.
//! Registered ids: 2365.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use super::change_music::strings;

const FLAGS: [BuffFlag; 3] = [BuffFlag::HPRegenUp, BuffFlag::SPRegenUp, BuffFlag::MPRegenUp];

/// Needs a string instrument (`strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// Every PC or pet of `area(s, 200, true)` gets the "Relaxation" buff for 30000 + 30000 * lv ms. No random
/// draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 30000 + 30000 * i32::from(lv);
    for act in area::area(w, s, 200, true) {
        if w.resolve(act).is_some_and(|a| matches!(a.actor.actor_type(), ActorType::Pc | ActorType::Pet)) {
            let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
            additions::apply(w, act, default_buff(arg.skill.clone(), "Relaxation", life, life, beh));
        }
    }
}

/// hp/mp/sp regen `±= 25` and the three regen-up flags, then the buff-change broadcast.
fn regen(w: &mut World, a: ActorKey, on: bool) {
    let v: i16 = if on { 25 } else { -25 };
    if let Ok(x) = w.actor_mut(a) {
        let s = &mut x.status;
        s.hp_recover_skill = s.hp_recover_skill.wrapping_add(v);
        s.mp_recover_skill = s.mp_recover_skill.wrapping_add(v);
        s.sp_recover_skill = s.sp_recover_skill.wrapping_add(v);
    }
    FLAGS.iter().for_each(|&f| set_flag(w, a, f, on));
    bc(w, a);
}

/// Turns the regen bonus on.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    regen(w, a, true);
}

/// Turns the regen bonus off.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    regen(w, a, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 1: only the PC (the partner is no PC/PET) gets 60000 ms, regen +25.
    #[tokio::test(start_paused = true)]
    async fn relaxation_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2365, pc, pc, 1).0, -5);
        give_strings(&mut fx);
        fx.script([]);
        assert_eq!(cast(&mut fx, 2365, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [apply("Relaxation", pc, 60000)]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.sp_recover_skill).ok(), Some(25));
        assert!(flag(&fx, pc, BuffFlag::MPRegenUp));
        fx.t.advance(60_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.sp_recover_skill).ok(), Some(0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2365");
    }
}
