//! Striker skill 310: an empty marker passive for a bow in the right hand.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies an empty passive on the caster, active with a BOW in a PC's right hand (a non-PC gets it inactive).
/// Nothing reads it. RNG: none.
// intentional: it is stored under "ChgstSwoDamUp", the same name as skill 314, so whichever of 310/314 is applied
// later replaces the other
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let active = hand(w, s, EquipSlot::RightHand) == Some(ItemType::BOW);
    marker(w, s, arg, "ChgstSwoDamUp", active);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{run, traced};

    /// Empty hands: stored inactive. A mob caster also gets it, inactive.
    #[test]
    fn chgst_arr_dam_up_trace() {
        let mut fx = SkillFixture::new();
        traced(&mut fx, 310, 1, "ChgstSwoDamUp", false);
        let mob = fx.mob;
        run(&mut fx, 310, mob, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ChgstSwoDamUp".into(), target: mob, life: 0 }]);
    }

    /// 310 and 314 share the addition name; the later proc owns the entry.
    #[test]
    fn chgst_name_collision_kept() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        run(&mut fx, 314, pc, pc, 2);
        run(&mut fx, 310, pc, pc, 3);
        let id = lumeris_map_core::combat::additions::get(&fx.t.w, pc, "ChgstSwoDamUp").and_then(|b| b.core.skill.as_ref().map(|s| s.data.id));
        assert_eq!(id, Some(310));
    }
}
