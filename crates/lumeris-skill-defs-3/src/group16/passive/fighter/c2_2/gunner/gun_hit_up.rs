//! Gunner skill 210: ranged hit bonus with dual guns.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const HIT_RANGED_ADD: [i32; 6] = [0, 3, 6, 10, 15, 20];
const FIELDS: [(&str, Field); 1] = [("GunHitUp_hit_ranged", |s| &mut s.hit_ranged_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PCs only: applies the passive "GunHitUp", active with a DUALGUN in the right hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = hand(w, s, EquipSlot::RightHand) == Some(ItemType::DUALGUN);
    apply_passive(w, s, arg, "GunHitUp", on, start, end);
}

/// hit_ranged `+HIT_RANGED_ADD[lv]`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // a level past the table leaves the stats unchanged
    let Some(&v) = HIT_RANGED_ADD.get(usize::from(level(c))) else { return };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
}

/// Takes the bonus back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, traced};

    #[test]
    fn gun_hit_up_trace() {
        traced(&mut SkillFixture::new(), 210, 1, "GunHitUp", false);
        round_trip(210, 3, "GunHitUp", (start, end), |s| [s.hit_ranged_skill], [10]);
        round_trip(210, 5, "GunHitUp", (start, end), |s| [s.hit_ranged_skill], [20]);
    }
}
