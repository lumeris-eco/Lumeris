//! Eraser skill Purger: toggles the "Eraser" stance on the caster (or its possession host).
//! Registered ids: 3364.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Toggle: while the caster has "Eraser" it ends; otherwise "Eraser" goes on the possession host for
/// `30000+30000·lv` ms (period 1000). RNG: none.
// Only a PC caster applies the stance; any other caster stops before the apply.
// security: the toggle tests and ends the caster's own "Eraser", never the aimed target's, so an aimed cast cannot
// strip another actor's stance; the new buff still goes on the host.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let real = get_possessed_actor(w, s);
    if additions::has(w, s, "Eraser") {
        additions::end_only(w, s, "Eraser");
        return;
    }
    if w.pc(s).is_err() {
        return;
    }
    let life = 30000 + 30000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, real, default_buff(arg.skill.clone(), "Eraser", life, 1000, beh));
}

/// Speed -100 (stored), `purger_lv` set to the level, the power-up flag set, BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("Eraser_speed", 100);
    let l = u8::try_from(lv_index(c)).unwrap_or(0);
    if let Ok(x) = w.actor_mut(a) {
        x.status.purger_lv = l;
        x.status.speed_skill = x.status.speed_skill.wrapping_sub(100);
    }
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, true);
    bc(w, a, true);
}

/// Restores the stored speed, clears `purger_lv` and the flag, BC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("Eraser_speed");
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_add(v);
        x.status.purger_lv = 0;
    }
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::cast;

    /// lv 2: Eraser 90 s (period 1000), `purger_lv` 2, speed -100; a second cast toggles it off.
    #[test]
    fn purger_lv2_trace_and_toggle() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3364, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Eraser".into(), target: pc, life: 90000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.purger_lv, a.status.speed_skill));
        assert_eq!(st(&fx), Ok((2, -100)));
        cast(&mut fx, 3364, 2, pc, pc);
        assert_eq!(st(&fx), Ok((0, 0)));
        assert!(!additions::has(&fx.t.w, pc, "Eraser"));
        assert!(fx.rng_args().is_empty());
    }

    /// Purger aimed at another actor leaves that actor's Eraser alone and buffs the caster.
    #[test]
    fn purger_aimed_at_another_actor_toggles_the_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| additions::apply(w, mob, default_buff(None, "Eraser", 60000, 1000, FnBehavior::default())));
        cast(&mut fx, 3364, 1, pc, mob);
        assert!(additions::has(&fx.t.w, mob, "Eraser"), "the other actor keeps its stance");
        assert!(additions::has(&fx.t.w, pc, "Eraser"));
        fx.trace();
    }

    /// While possessing, the toggle tests the caster, so a recast applies the host's Eraser again.
    #[test]
    fn purger_while_possessing_refreshes_the_host() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let map = fx.t.w.actor(pc).expect("pc").map_id;
        let (_, host) = fx.t.add_pc(map, 10050, 10050);
        let host_id = fx.t.w.actor(host).expect("host").actor_id.0;
        fx.t.w.pc_mut(pc).expect("pc").possession_target = host_id;
        cast(&mut fx, 3364, 1, pc, pc);
        cast(&mut fx, 3364, 1, pc, pc);
        assert!(additions::has(&fx.t.w, host, "Eraser"), "the host keeps Eraser");
        assert!(!additions::has(&fx.t.w, pc, "Eraser"));
        fx.trace();
    }
}
