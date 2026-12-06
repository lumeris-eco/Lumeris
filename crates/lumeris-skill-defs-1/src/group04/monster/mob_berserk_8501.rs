//! Monster skill 8501: mob berserk, a passive that turns on when the target is low on HP.
//! Registered ids: 8501.

use lumeris_map_core::combat::additions::concrete::{berserk, default_passive_skill};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// d below 60 % HP → `w.rnd(0, 99) < 90` activates the passive "MobBerserk" on s, whose start applies
/// `berserk(60000)`. RNG: `w.rnd(0, 99)` (only when d is below 60 %).
// intentional: the HP test reads d while the passive goes on s
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut active = false;
    #[allow(clippy::cast_precision_loss)]
    let low = w.resolve(d).is_some_and(|x| x.actor.hp < cast_u32_f32(x.actor.max_hp as f32 * 0.6f32));
    // activation roll
    if low && w.rnd(0, 99) < 90 {
        active = true;
    }
    let mut b = default_passive_skill(arg.skill.clone(), "MobBerserk", active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), ..Default::default() }));
    additions::apply(w, s, b);
}

/// Passive start: applies `berserk(60000)`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    additions::apply(w, a, berserk(c.skill.clone(), 60000));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    #[test]
    fn mob_berserk_trace() {
        let mut fx = SkillFixture::new();
        fx.t.w.actor_mut(fx.mob).unwrap().hp = 599;
        fx.script([89]);
        fcast!(fx, 8501, mob, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert!(additions::has(&fx.t.w, fx.mob, "MobBerserk"));
        assert!(additions::has(&fx.t.w, fx.mob, "Berserk"));
    }

    /// At 60 % HP there is no draw and the passive stays inactive (no Berserk).
    #[test]
    fn mob_berserk_high_hp_no_draw() {
        let mut fx = SkillFixture::new();
        fx.t.w.actor_mut(fx.mob).unwrap().hp = 600;
        fx.script([]);
        fcast!(fx, 8501, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert!(!additions::has(&fx.t.w, fx.mob, "Berserk"));
    }

    /// The HP test reads d (the low-HP PC) while the passive lands on the caster.
    #[test]
    fn mob_berserk_reads_target_hp() {
        let mut fx = SkillFixture::new();
        fx.t.w.actor_mut(fx.pc).unwrap().hp = 10;
        fx.script([0]);
        fcast!(fx, 8501, mob, pc, 1);
        assert!(additions::has(&fx.t.w, fx.mob, "Berserk"));
        assert!(!additions::has(&fx.t.w, fx.pc, "Berserk"));
    }
}
