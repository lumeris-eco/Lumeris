//! Partner skill 15459: the 420 s killing mark buff ("Efuikasu").
//! Registered ids: 15459.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, set_flag};

/// -1 while the caster has "Efuikasu", else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Efuikasu") { -1 } else { 0 }
}

/// Puts a 420000 ms "Efuikasu" buff on the caster. RNG: none.
// the caster's own kill counter rides on the addition, so no caster ever picks up another caster's value
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let counter = w.resolve(s).map_or(0, |x| x.actor.killing_mark_counter);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    let mut b = default_buff(arg.skill.clone(), "Efuikasu", 420000, 420000, beh);
    b.core.set_var("KillingMarkCounter", counter);
    additions::apply(w, s, b);
}

/// Restores the counter (clamped to 0..=20) and sets the killing mark flag.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.killing_mark_counter = c.var("KillingMarkCounter").clamp(0, 20) as _;
    }
    set_flag(w, a, BuffFlag::KillingMark, true);
    bc(w, a, true);
}

/// Resets the counter and clears the killing mark flag.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.killing_mark_counter = 0;
    }
    set_flag(w, a, BuffFlag::KillingMark, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    /// The first caster's 25 is clamped to 20; a second caster with counter 0 keeps its own 0.
    #[test]
    fn you_can_praise_more_own_counter_fix() {
        let mut fx = SkillFixture::new();
        let (pc, pa) = (fx.pc, fx.partner);
        fx.t.step(|w| w.actor_mut(pc).unwrap().killing_mark_counter = 25);
        fx.script([]);
        fcast!(fx, 15459, pc, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Efuikasu".into(), target: pc, life: 420000 }]);
        assert_eq!(fx.t.w.actor(pc).unwrap().killing_mark_counter, 20);
        fcast!(fx, 15459, partner, mob, 1);
        assert_eq!(fx.t.w.actor(pa).unwrap().killing_mark_counter, 0);
        let (r, _) = fcast!(fx, 15459, pc, mob, 1);
        assert_eq!(r, -1);
    }
}
