//! Gladiator skill Gladiator: a toggled stance on the caster.
//! Registered ids: 3362.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const LIFETIME: [i32; 6] = [0, 180000, 150000, 120000, 90000, 60000];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Toggles `"Gladiator"` (period 1000) on the caster; the level comes from the arg's skill. RNG: none.
// Only a PC caster toggles the stance; any other caster stops here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    if additions::has(w, s, "Gladiator") {
        additions::end_only(w, s, "Gladiator");
        return;
    }
    let l = usize::from(arg.skill.as_ref().map_or(0, |k| k.level));
    // a level outside the table does nothing
    let Some(&life) = LIFETIME.get(l) else { return };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "Gladiator", life, 1000, beh));
}

/// Speed -100 (stored), the power-up flag set, BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("Gladiator_speed", 100);
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_sub(100);
    }
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, true);
    bc(w, a, true);
}

/// Restores the stored speed, clears the flag, BC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("Gladiator_speed");
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_add(v);
    }
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    #[test]
    fn gladiator_lv3_trace_and_toggle() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3362, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Gladiator".into(), target: pc, life: 120000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.speed_skill), Ok(-100));
        cast(&mut fx, 3362, 3, pc, pc);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.speed_skill), Ok(0));
        assert!(fx.rng_args().is_empty());
    }

    #[test]
    fn gladiator_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        run(&mut fx, 3362, 1, mob, mob);
        assert!(fx.trace().is_empty());
    }
}
