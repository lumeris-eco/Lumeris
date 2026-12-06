//! Soul Taker skill 3376: Transition, a toggle buff that swaps STR with MAG and DEX with AGI.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::{bc, flag};

/// -13 under "ModeChange".
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "ModeChange") { -13 } else { 0 }
}

/// Toggle on `d`: when absent, `default_buff("Transition", 30000 + 15000 * lv)`; when present, ends it
/// (`end_only`). RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if additions::has(w, d, "Transition") {
        additions::end_only(w, d, "Transition");
        return;
    }
    let life = 30_000 + 15_000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "Transition", life, life, beh));
}

/// `str - mag` moves from str_skill to mag_skill and `dex - agi` from dex_skill to agi_skill (base stats, fixed at
/// start).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // a non-PC target keeps the buff but gets no swap
    let Ok(pc) = w.pc(a) else { return };
    let sm = i32::from(pc.str) - i32::from(pc.mag);
    let da = i32::from(pc.dex) - i32::from(pc.agi);
    c.set_var("Change_str", sm);
    add(w, a, |s| &mut s.str_skill, sm.wrapping_neg());
    add(w, a, |s| &mut s.mag_skill, sm);
    c.set_var("Change_dex", da);
    add(w, a, |s| &mut s.dex_skill, da.wrapping_neg());
    add(w, a, |s| &mut s.agi_skill, da);
    flag(w, a, BuffFlag::AtkMatkSwap3RD, true);
    bc(w, a, true);
}

/// Swaps the stored amounts back and clears the flag.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (sm, da) = (c.var("Change_str"), c.var("Change_dex"));
    add(w, a, |s| &mut s.str_skill, sm);
    add(w, a, |s| &mut s.mag_skill, sm.wrapping_neg());
    add(w, a, |s| &mut s.dex_skill, da);
    add(w, a, |s| &mut s.agi_skill, da.wrapping_neg());
    flag(w, a, BuffFlag::AtkMatkSwap3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    fn st(fx: &SkillFixture) -> Option<(i16, i16, i16, i16)> {
        fx.t.w
            .actor(fx.pc)
            .ok()
            .map(|a| (a.status.str_skill, a.status.mag_skill, a.status.dex_skill, a.status.agi_skill))
    }

    #[test]
    fn transition_try_cast_blocked_by_mode_change() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3376, 1, pc, pc), 0);
        additions::apply(fx.w(), pc, default_buff(None, "ModeChange", 10_000, 10_000, FnBehavior::default()));
        assert_eq!(tc(&mut fx, 3376, 1, pc, pc), -13);
    }

    /// lv 2, base str 30 / mag 10 / dex 5 / agi 25: str -20 mag +20, dex +20 agi -20 for 60 s; recast ends it.
    #[test]
    fn transition_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            (p.str, p.mag, p.dex, p.agi) = (30, 10, 5, 25);
        }
        assert_eq!(cast(&mut fx, 3376, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Transition".into(), target: pc, life: 60_000 }]);
        assert_eq!(st(&fx), Some((-20, 20, 20, -20)));
        assert_eq!(cast(&mut fx, 3376, 2, pc, pc), 0);
        assert_eq!(st(&fx), Some((0, 0, 0, 0)));
        assert!(!additions::has(&fx.t.w, pc, "Transition"));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3376");
    }

    /// A non-PC target gets the buff without a swap.
    #[test]
    fn transition_on_a_mob_does_not_panic() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3376, 1, pc, mob);
        assert!(additions::has(&fx.t.w, mob, "Transition"));
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.str_skill).ok(), Some(0));
    }
}
