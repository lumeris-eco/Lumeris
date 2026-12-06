//! Short Sword Mastery (Scout passive): attack and melee hit with a short sword.
//! Registered ids: 110.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const FIELDS: [(&str, Field); 2] =
    [("ShortSwordMastery_Atk", |s| &mut s.min_atk1_skill), ("ShortSwordMastery_Hit", |s| &mut s.hit_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The passive "ShortSwordMastery" is created (active) only with a SHORT_SWORD in a PC's right hand; otherwise
/// nothing is applied. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if hand(w, s, EquipSlot::RightHand) == Some(ItemType::SHORT_SWORD) {
        apply_passive(w, s, arg, "ShortSwordMastery", true, start, end);
    }
}

/// min_atk1 `+5 * lv` (+5 more at lv5), hit_melee `+2 * lv` (+2 more at lv5).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let atk = lv * 5 + if lv == 5 { 5 } else { 0 };
    let hit = lv * 2 + if lv == 5 { 2 } else { 0 };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, atk), (FIELDS[1].0, FIELDS[1].1, hit)]);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, run};

    /// Empty hands: nothing applied.
    #[test]
    fn short_sword_mastery_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 110, pc, pc, 5);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        round_trip(110, 1, "ShortSwordMastery", (start, end), |s| [s.min_atk1_skill, s.hit_melee_skill], [5, 2]);
        round_trip(110, 5, "ShortSwordMastery", (start, end), |s| [s.min_atk1_skill, s.hit_melee_skill], [30, 12]);
    }
}
