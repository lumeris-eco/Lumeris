//! Swordman skill Parry: a parry stance buff.
//! Registered ids: 2100.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::check_skill_can_cast_for_weapon;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::has_weapon;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::status_msg;

/// For a PC the skill's weapon check first, then a weapon in either right-hand slot; else -5 (`arg.result` is
/// still 0 here).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    if w.pc(s).is_ok() && arg.skill.as_ref().is_some_and(|k| !check_skill_can_cast_for_weapon(w, s, k)) {
        return -5;
    }
    if has_weapon(w, s) { 0 } else { -5 }
}

/// Puts the "Parry" buff (`5000+4000*lv` ms) on `d`. RNG: none.
// The buff is stored on and acts on d; the client sends the caster itself as the target.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 5000 + 4000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "Parry", life, life, beh));
}

/// Sends the status-enter message.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    status_msg(w, a, c, true);
}

/// Sends the status-leave message.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    status_msg(w, a, c, false);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn parry_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        proc_only(&mut fx, 2100, mob, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Parry".into(), target: mob, life: 9000 }]);
        assert!(fx.rng_args().is_empty());
        fx.t.advance(9001).await;
        assert!(!additions::has(&fx.t.w, mob, "Parry"));
    }

    #[test]
    fn parry_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2100, pc, pc, 1).0, -5);
    }
}
