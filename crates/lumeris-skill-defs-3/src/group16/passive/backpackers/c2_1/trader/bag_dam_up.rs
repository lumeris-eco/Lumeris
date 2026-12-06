//! Bag damage up (Trader passive): attack and melee hit while a handbag is equipped.
//! Registered ids: 906.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const ATK: [i32; 6] = [0, 5, 10, 15, 20, 30];
const HIT: [i32; 6] = [0, 2, 2, 2, 2, 3];
const FIELDS: [(&str, Field); 7] = [
    ("BagDamUp_max_atk1", |s| &mut s.max_atk1_skill),
    ("BagDamUp_max_atk2", |s| &mut s.max_atk2_skill),
    ("BagDamUp_max_atk3", |s| &mut s.max_atk3_skill),
    ("BagDamUp_min_atk1", |s| &mut s.min_atk1_skill),
    ("BagDamUp_min_atk2", |s| &mut s.min_atk2_skill),
    ("BagDamUp_min_atk3", |s| &mut s.min_atk3_skill),
    ("BagDamUp_hit_melee", |s| &mut s.hit_melee_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies passive "BagDamUp" on the caster, active iff `is_equipment_right(LEFT_HANDBAG, HANDBAG)` (true for any
/// non-PC). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let active = is_equipment_right(w, s, &[ItemType::LEFT_HANDBAG, ItemType::HANDBAG]);
    apply_passive(w, s, arg, "BagDamUp", active, start, end);
}

/// Adds `ATK[lv]` to min/max atk1-3 and `HIT[lv]` to hit_melee.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(level(c));
    // a level past the table ends the handler here and adds nothing
    let (Some(&atk), Some(&hit)) = (ATK.get(lv), HIT.get(lv)) else { return };
    let list: Vec<_> = FIELDS.iter().enumerate().map(|(i, &(k, f))| (k, f, if i < 6 { atk } else { hit })).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_db::status::Status;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, run, traced};

    fn f(s: &Status) -> [i16; 7] {
        [s.max_atk1_skill, s.max_atk2_skill, s.max_atk3_skill, s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill, s.hit_melee_skill]
    }

    /// Empty hands: inactive on a PC; a mob passes `is_equipment_right` and gets it active.
    #[test]
    fn bag_dam_up_trace() {
        let mut fx = SkillFixture::new();
        traced(&mut fx, 906, 5, "BagDamUp", false);
        let mob = fx.mob;
        run(&mut fx, 906, mob, mob, 1);
        assert_eq!(lumeris_map_core::combat::additions::get(&fx.t.w, mob, "BagDamUp").map(|b| b.core.activated), Some(true));
    }

    #[test]
    fn bag_dam_up_values() {
        round_trip(906, 1, "BagDamUp", (start, end), f, [5, 5, 5, 5, 5, 5, 2]);
        round_trip(906, 5, "BagDamUp", (start, end), f, [30, 30, 30, 30, 30, 30, 3]);
    }
}
