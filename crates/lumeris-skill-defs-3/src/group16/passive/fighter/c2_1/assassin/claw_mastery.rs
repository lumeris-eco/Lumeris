//! Claw Mastery (Assassin passive): attack and melee hit with a claw.
//! Registered ids: 118.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const FIELDS: [(&str, Field); 4] = [
    ("ClawMastery_min_atk1", |s| &mut s.min_atk1_skill),
    ("ClawMastery_min_atk2", |s| &mut s.min_atk2_skill),
    ("ClawMastery_min_atk3", |s| &mut s.min_atk3_skill),
    ("ClawMastery_hit_melee", |s| &mut s.hit_melee_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PCs only; passive "ClawMastery", active with a CLAW in the right hand. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = hand(w, s, EquipSlot::RightHand) == Some(ItemType::CLAW);
    apply_passive(w, s, arg, "ClawMastery", on, start, end);
}

/// min_atk1-3 `+10 + 10 * lv`, hit_melee `+4 * lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let list: Vec<_> = FIELDS.iter().enumerate().map(|(i, &(k, f))| (k, f, if i < 3 { 10 + 10 * lv } else { 4 * lv })).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, traced};

    #[test]
    fn claw_mastery_trace() {
        traced(&mut SkillFixture::new(), 118, 2, "ClawMastery", false);
        let f = |s: &lumeris_db::status::Status| [s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill, s.hit_melee_skill];
        round_trip(118, 1, "ClawMastery", (start, end), f, [20, 20, 20, 4]);
        round_trip(118, 5, "ClawMastery", (start, end), f, [60, 60, 60, 20]);
    }
}
