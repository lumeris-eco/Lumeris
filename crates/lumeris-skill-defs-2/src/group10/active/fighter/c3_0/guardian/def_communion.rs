//! Guardian skill 3355: DEF Communion, a party defence buff.
//! Registered ids: 3355.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{communion_try_cast, lv_index};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, communion_proc, flag};

/// Needs a party; see `communion_try_cast`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    communion_try_cast(w, s)
}

/// The shared communion proc with the non-zero party id test, buff `"DEFCommunion"`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    communion_proc(w, s, arg, "DEFCommunion", true, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
}

/// Adds `68 + 30 * lv_index` to `def_add_skill`, raises DefUp3RD and broadcasts BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 68 + 30 * i32::try_from(lv_index(c)).unwrap_or(0);
    c.set_var("DEFCommunion", v);
    add(w, a, |s| &mut s.def_add_skill, v);
    flag(w, a, BuffFlag::DefUp3RD, true);
    bc(w, a, true);
}

/// Reverts the stored `def_add_skill` bonus, clears DefUp3RD and broadcasts BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.def_add_skill, c.var("DEFCommunion").wrapping_neg());
    flag(w, a, BuffFlag::DefUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{entry, party, with_level};

    #[test]
    fn def_communion_try_cast_needs_a_party() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(3355), fx.pc, fx.pc, 1), -12);
    }

    /// lv 2: def_add +128 for 600 s on the caster, reverted on removal.
    #[test]
    fn def_communion_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        party(&mut fx);
        let pc = fx.pc;
        let mut arg = with_level(&fx, 3355, 2, pc, pc);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 2));
        assert_eq!(fx.trace(), [Tr::Apply { name: "DEFCommunion".into(), target: pc, life: 600_000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.def_add_skill), Ok(128));
        additions::remove(&mut fx.t.w, pc, "DEFCommunion");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.def_add_skill), Ok(0));
        assert!(fx.rng_args().is_empty());
    }
}
