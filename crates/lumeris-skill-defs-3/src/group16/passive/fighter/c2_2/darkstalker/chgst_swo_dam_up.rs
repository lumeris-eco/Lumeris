//! Dark Stalker skill 314: an empty marker passive for a sword in the right hand.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

const VALUES: [u16; 6] = [0, 12, 14, 16, 18, 20];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>) -> bool {
    matches!(right, Some(ItemType::SHORT_SWORD | ItemType::SWORD | ItemType::RAPIER))
}

/// Applies the empty passive "ChgstSwoDamUp" on the caster, active with a SHORT_SWORD, SWORD or RAPIER in the right
/// hand; the level is checked against the unused `VALUES` table first. Nothing reads it. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level past the table ends the skill here
    if VALUES.get(usize::from(lv)).is_none() {
        return;
    }
    // a non-PC caster has no right hand, so it gets the passive inactive
    let on = active(hand(w, s, EquipSlot::RightHand));
    marker(w, s, arg, "ChgstSwoDamUp", on);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{run, traced};

    #[test]
    fn chgst_swo_dam_up_trace() {
        assert!(active(Some(ItemType::SHORT_SWORD)) && active(Some(ItemType::SWORD)) && active(Some(ItemType::RAPIER)));
        assert!(!active(Some(ItemType::AXE)) && !active(None));
        traced(&mut SkillFixture::new(), 314, 5, "ChgstSwoDamUp", false);
    }

    /// A non-PC caster gets the passive stored inactive.
    #[test]
    fn chgst_swo_dam_up_non_pc_is_inactive() {
        let mut fx = SkillFixture::new();
        let p = fx.partner;
        run(&mut fx, 314, p, p, 1);
        let on = lumeris_map_core::combat::additions::get(&fx.t.w, p, "ChgstSwoDamUp").map(|b| b.core.activated);
        assert_eq!(on, Some(false));
    }
}
