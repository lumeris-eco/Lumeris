//! Eraser skill Efuikasu: the killing-mark buff, carrying the host's kill counter.
//! Registered ids: 2486.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const LIFETIME: [i32; 6] = [0, 180000, 240000, 300000, 360000, 420000];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts "Efuikasu" for `LIFETIME[lv]` ms on the possession host; the counter is the host's own
/// `killing_mark_counter`, and the possession state decides the cap. RNG: none.
// security: the counter and the host flag travel in the buff's own vars, so a fresh cast never inherits another
// player's stack. Only a PC caster applies the buff; any other caster stops here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    // a level outside the table does nothing
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    let real = get_possessed_actor(w, s);
    let counter = w.resolve(real).map_or(0, |a| a.actor.killing_mark_counter);
    let mut b = default_buff(
        arg.skill.clone(),
        "Efuikasu",
        life,
        life,
        FnBehavior { start: Some(start), end: Some(end), ..Default::default() },
    );
    b.core.set_var("Efuikasu_counter", counter);
    b.core.set_var("Efuikasu_host", i32::from(real != s));
    additions::apply(w, real, b);
}

/// Sets the counter (capped at 10 while possessing, else 20), the soul-use mark and the killing-mark flag, BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (host, n) = (c.var("Efuikasu_host") != 0, c.var("Efuikasu_counter"));
    if let Ok(x) = w.actor_mut(a) {
        x.killing_mark_soul_use = host;
        x.killing_mark_counter = n.min(if host { 10 } else { 20 });
    }
    flag(w, a, BuffFlag::KillingMark, true);
    bc(w, a, true);
}

/// Clears the counter, the soul-use mark and the flag, BC.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.killing_mark_soul_use = false;
        x.killing_mark_counter = 0;
    }
    flag(w, a, BuffFlag::KillingMark, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    /// lv 1 with counter 25: capped to 20 (no possession), KillingMark set; the end zeroes it.
    #[test]
    fn efuikasu_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.killing_mark_counter = 25;
        }
        assert_eq!(cast(&mut fx, 2486, 1, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Efuikasu".into(), target: pc, life: 180000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.killing_mark_counter, a.buff.test(BuffFlag::KillingMark)));
        assert_eq!(st(&fx), Ok((20, true)));
        additions::remove(&mut fx.t.w, pc, "Efuikasu");
        assert_eq!(st(&fx), Ok((0, false)));
        assert!(fx.rng_args().is_empty());
    }

    /// A fresh cast with counter 0 stays 0 even after an earlier cast had a stack.
    #[test]
    fn efuikasu_counter_not_shared() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.killing_mark_counter = 15;
        }
        run(&mut fx, 2486, 1, pc, pc);
        additions::remove(&mut fx.t.w, pc, "Efuikasu");
        run(&mut fx, 2486, 1, pc, pc);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.killing_mark_counter), Ok(0));
    }

    #[test]
    fn efuikasu_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        run(&mut fx, 2486, 1, mob, mob);
        assert!(fx.trace().is_empty());
    }
}
