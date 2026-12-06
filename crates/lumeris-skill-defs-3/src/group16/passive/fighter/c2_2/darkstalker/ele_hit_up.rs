//! Dark Stalker skill 501: Break Ward, an empty marker passive for a short sword or hammer.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

const VALUES: [u16; 6] = [0, 3, 6, 9, 12, 15];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>) -> bool {
    matches!(right, Some(ItemType::SHORT_SWORD | ItemType::HAMMER))
}

/// Applies the empty passive "BreakWard" on `d`, active when the caster is a PC with a SHORT_SWORD or HAMMER in the
/// right hand; the level is checked against the unused `VALUES` table first. Nothing reads it. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level past the table ends the skill here
    if VALUES.get(usize::from(lv)).is_none() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    marker(w, d, arg, "BreakWard", on);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::traced;

    #[test]
    fn ele_hit_up_trace() {
        assert!(active(Some(ItemType::SHORT_SWORD)) && active(Some(ItemType::HAMMER)));
        assert!(!active(Some(ItemType::SWORD)) && !active(None));
        traced(&mut SkillFixture::new(), 501, 5, "BreakWard", false);
    }
}
