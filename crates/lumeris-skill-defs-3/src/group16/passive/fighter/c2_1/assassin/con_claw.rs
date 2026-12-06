//! Continuous Claw (Assassin passive): combo rate and combo count with a claw.
//! Registered ids: 947.
//!
//! Also holds the combo handler body shared with the spear and sword combo passives.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// `combo_rate_skill += rate as i16; combo_skill = combo` (end: `-= rate`, `combo_skill = combo - 1`). The combo
/// roll of an attack reads it: a draw in `0..99` below `combo_rate_skill` combos.
// intentional: `combo_skill` is assigned, not stacked, so one passive's end resets what another set (the client shows
// the hit count)
pub(crate) fn combo(w: &mut World, a: ActorKey, rate: i32, combo: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.combo_rate_skill = x.status.combo_rate_skill.wrapping_add(cast_i16(rate));
        x.status.combo_skill = combo;
    }
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PCs only; passive "ConClaw", active with a CLAW in the right hand. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = hand(w, s, EquipSlot::RightHand) == Some(ItemType::CLAW);
    apply_passive(w, s, arg, "ConClaw", on, start, end);
}

/// Rate `+25 + 5 * lv`, combo 3.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    combo(w, a, 25 + 5 * i32::from(level(c)), 3);
}

/// Rate `-(25 + 5 * lv)`, combo 2.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    combo(w, a, -(25 + 5 * i32::from(level(c))), 2);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};
    use crate::group16::passive::fighter::c2_1::knight::con_spear;

    #[test]
    fn con_claw_trace() {
        traced(&mut SkillFixture::new(), 947, 10, "ConClaw", false);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 947, 10, "ConClaw", start, end);
        assert_eq!((st(&fx, pc).combo_rate_skill, st(&fx, pc).combo_skill), (75, 3));
        additions::remove(&mut fx.t.w, pc, "ConClaw");
        assert_eq!((st(&fx, pc).combo_rate_skill, st(&fx, pc).combo_skill), (0, 2));
    }

    /// Assigned, not stacked: the sword combo start overwrites the claw combo's 3 with 2; the claw end then sets 2
    /// while the sword combo is active, and the sword end sets 1.
    #[test]
    fn combo_skill_is_assigned_not_stacked() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 947, 1, "ConClaw", start, end);
        forced(&mut fx, 956, 1, "ConSword", con_spear::start, con_spear::end);
        assert_eq!(st(&fx, pc).combo_skill, 2);
        additions::remove(&mut fx.t.w, pc, "ConClaw");
        assert_eq!((st(&fx, pc).combo_rate_skill, st(&fx, pc).combo_skill), (2, 2));
        additions::remove(&mut fx.t.w, pc, "ConSword");
        assert_eq!((st(&fx, pc).combo_rate_skill, st(&fx, pc).combo_skill), (0, 1));
    }
}
