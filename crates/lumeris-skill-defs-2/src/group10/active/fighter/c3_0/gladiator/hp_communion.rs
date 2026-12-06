//! Gladiator skill HP Communion: a party-wide max HP buff.
//! Registered ids: 3350.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{communion_try_cast, lv_index};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, communion_proc, flag};

const MAX_HP: [i32; 6] = [0, 800, 1100, 1400, 1700, 2000];

/// Requires a party (`communion_try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    communion_try_cast(w, s)
}

/// The party-wide buff "HPCommunion" without the party id test. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    communion_proc(w, s, arg, "HPCommunion", false, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
}

/// Adds `MAX_HP[level]` to `hp_skill` (stored), sets the flag, BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // a level outside the table adds nothing
    let Some(&v) = MAX_HP.get(lv_index(c)) else { return };
    c.set_var("HPCommunion_MaxHP", v);
    add(w, a, |s| &mut s.hp_skill, v);
    flag(w, a, BuffFlag::MaxHPUp3RD, true);
    bc(w, a, true);
}

/// Removes the stored HP bonus, clears the flag, BC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.hp_skill, c.var("HPCommunion_MaxHP").wrapping_neg());
    flag(w, a, BuffFlag::MaxHPUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{entry, party, with_level};

    #[test]
    fn hp_communion_try_cast_needs_a_party() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(3350), fx.pc, fx.pc, 1), -12);
    }

    /// lv 4: hp_skill +1700, reverted on removal.
    #[test]
    fn hp_communion_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        party(&mut fx);
        let pc = fx.pc;
        let mut arg = with_level(&fx, 3350, 4, pc, pc);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 4));
        assert_eq!(fx.trace(), [Tr::Apply { name: "HPCommunion".into(), target: pc, life: 600_000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.hp_skill), Ok(1700));
        additions::remove(&mut fx.t.w, pc, "HPCommunion");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.hp_skill), Ok(0));
        assert!(fx.rng_args().is_empty());
    }
}
