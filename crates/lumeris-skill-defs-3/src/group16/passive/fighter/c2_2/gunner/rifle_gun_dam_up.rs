//! Gunner skill 126: attack and ranged hit bonus with a rifle.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i32_f64;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const FIELDS: [(&str, Field); 4] = [
    ("RifleGunDamUp_min_atk1", |s| &mut s.min_atk1_skill),
    ("RifleGunDamUp_min_atk2", |s| &mut s.min_atk2_skill),
    ("RifleGunDamUp_min_atk3", |s| &mut s.min_atk3_skill),
    ("RifleGunDamUp_hit_ranged", |s| &mut s.hit_ranged_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PCs only: applies the passive "RifleGunDamUp", active with a RIFLE in the right hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = hand(w, s, EquipSlot::RightHand) == Some(ItemType::RIFLE);
    apply_passive(w, s, arg, "RifleGunDamUp", on, start, end);
}

/// The hit bonus in f64: `floor(hit_ranged * (0.01 * lv + 1)) + lv`, truncated to i32.
// intentional: the bonus adds a full copy of the current ranged hit (client-visible)
fn hit(hit_ranged: u16, lv: u8) -> i32 {
    cast_i32_f64((f64::from(hit_ranged) * (0.01 * f64::from(lv) + 1.0)).floor() + f64::from(lv))
}

/// min_atk1-3 `+25 + 5 * lv`, hit_ranged `+hit(lv)`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = level(c);
    let Ok(h) = w.actor(a).map(|x| hit(x.status.hit_ranged, lv)) else { return };
    let atk = 25 + 5 * i32::from(lv);
    let list: Vec<_> = FIELDS.iter().enumerate().map(|(i, &(k, f))| (k, f, if i < 3 { atk } else { h })).collect();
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

    /// Expected values, h 100/200/300: lv1 102/203/304 … lv5 110/215/320.
    #[test]
    fn rifle_gun_dam_up_trace() {
        traced(&mut SkillFixture::new(), 126, 1, "RifleGunDamUp", false);
        let want = [[102, 203, 304], [104, 206, 308], [106, 209, 312], [108, 212, 316], [110, 215, 320]];
        for (lv, row) in (1u8..=5).zip(want) {
            for (h, v) in [100u16, 200, 300].into_iter().zip(row) {
                assert_eq!(hit(h, lv), v, "lv {lv} h {h}");
            }
        }
        round_trip(126, 2, "RifleGunDamUp", (start, end), |s| [s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill], [35, 35, 35]);
    }
}
