//! Soul Taker skill 3369: Soul Taker, a toggle buff that raises the caster's dark magic element bonus.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, Class, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::{bc, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Toggle: when absent, applies the `SoulTakerBuff` on the caster for (30 + 30 * lv) * 1000 ms with a 1000 ms
/// period and the variable `rate = 175 + 25 * lv` (nothing reads it); when present, ends it (`end_only`). RNG: none.
// presence is tested on the caster, the same actor the toggle acts on; the target's additions do not matter
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if additions::has(w, s, "SoulTaker") {
        additions::end_only(w, s, "SoulTaker");
        return;
    }
    let lv = i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    let mut b = default_buff(arg.skill.clone(), "SoulTaker", (30 + lv * 30) * 1000, 1000, beh);
    b.class = Class::Custom("SoulTakerBuff");
    b.core.set_var("rate", 175 + lv * 25);
    additions::apply(w, s, b);
}

/// Stores `SoulTaker = 175 + 25 * lv` (the dark magic element bonus reads it, in percent) and lowers speed_skill by
/// 100.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let rate = 175 + 25 * i32::try_from(lv_index(c)).unwrap_or(0);
    c.vars.retain(|(k, _)| k != "SoulTaker");
    c.set_var("SoulTaker", rate);
    c.vars.retain(|(k, _)| k != "SoulTaker_speed");
    c.set_var("SoulTaker_speed", 100);
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_sub(100);
    }
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, true);
    bc(w, a, true);
}

/// Drops the bonus, gives the speed back and clears the flag.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "SoulTaker");
    let speed = c.var("SoulTaker_speed");
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_add(speed);
    }
    c.vars.retain(|(k, _)| k != "SoulTaker_speed");
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 3: 120 s buff, variable `SoulTaker = 250`, speed -100; a recast toggles it off; no draw.
    #[test]
    fn soul_taker_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3369, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SoulTaker".into(), target: pc, life: 120_000 }]);
        assert_eq!(additions::variable(&fx.t.w, pc, "SoulTaker", "SoulTaker"), Some(250));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.speed_skill).ok(), Some(-100));
        assert_eq!(cast(&mut fx, 3369, 3, pc, pc), 0);
        assert!(!additions::has(&fx.t.w, pc, "SoulTaker"));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.speed_skill).ok(), Some(0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3369");
    }

    /// Cast on a mob that has "SoulTaker" while the caster has none: the caster gets the buff.
    #[test]
    fn soul_taker_tests_the_caster() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        additions::apply(fx.w(), mob, default_buff(None, "SoulTaker", 10_000, 10_000, FnBehavior::default()));
        assert_eq!(cast(&mut fx, 3369, 1, pc, mob), 0);
        assert!(additions::has(&fx.t.w, pc, "SoulTaker"));
        assert!(additions::has(&fx.t.w, mob, "SoulTaker"));
    }
}
