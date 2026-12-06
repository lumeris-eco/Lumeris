//! Passive skill 128: two-handed gun mastery.
//! Registered ids: 128.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::prelude::*;

use super::max_hp_up::apply_passive;
// The start and end handlers are the same as spear mastery's.
use super::spear_mastery::{end, start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PCs only; passive "TwoHandGunMastery", active when `is_equipment_right(DUALGUN, SPEAR)`; start/end:
/// `min_atk2_skill += 5 * lv (+5 at lv 5)`, `hit_melee_skill += 2 * lv (+2 at lv 5)`. RNG: none.
// intentional: the gate also accepts a SPEAR, which the client shows
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = is_equipment_right(w, s, &[ItemType::DUALGUN, ItemType::SPEAR]);
    apply_passive(w, s, arg, "TwoHandGunMastery", on, start, end);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{forced, inactive, passive_round_trip, st};

    #[test]
    fn two_hand_gun_mastery_gate_closed_on_empty_hand() {
        inactive(&mut SkillFixture::new(), 128, 1, "TwoHandGunMastery", |s| s.min_atk2_skill);
    }

    /// lv 5 → min_atk2 +30, hit_melee +12.
    #[test]
    fn two_hand_gun_mastery_lv5_trace() {
        let mut fx = SkillFixture::new();
        forced(&mut fx, 128, 5, "TwoHandGunMastery", start, end);
        assert_eq!(st(&fx, fx.pc).hit_melee_skill, 12);
        passive_round_trip(&mut fx, "TwoHandGunMastery", |s| s.min_atk2_skill, 30);
    }
}
