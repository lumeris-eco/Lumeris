//! Harvest Master (Harvest passive): sets the harvest master level that cuts MP/SP costs.
//! Registered ids: 993.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// `-14` unless the right hand holds a CARD (never reached for a passive).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if is_equipment_right(w, s, &[ItemType::CARD]) { 0 } else { -14 }
}

/// Applies the always-active passive "HarvestMaster" on the caster. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "HarvestMaster", true, start, end);
}

/// Sets `harvest_master_lv` to the skill level; the MP/SP cost cut of skill use reads it.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.harvest_master_lv = level(c);
    }
}

/// Resets `harvest_master_lv` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.harvest_master_lv = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced, try_};

    #[test]
    fn harvest_master_trace() {
        traced(&mut SkillFixture::new(), 993, 1, "HarvestMaster", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 993, 1, "HarvestMaster", start, end);
        assert_eq!(st(&fx, pc).harvest_master_lv, 1);
        forced(&mut fx, 993, 5, "HarvestMaster", start, end);
        assert_eq!(st(&fx, pc).harvest_master_lv, 5);
        additions::remove(&mut fx.t.w, pc, "HarvestMaster");
        assert_eq!(st(&fx, pc).harvest_master_lv, 0);
    }

    /// Empty right hand → -14.
    #[test]
    fn harvest_master_try_cast_needs_a_card() {
        assert_eq!(try_(&mut SkillFixture::new(), 993, 1), -14);
    }
}
