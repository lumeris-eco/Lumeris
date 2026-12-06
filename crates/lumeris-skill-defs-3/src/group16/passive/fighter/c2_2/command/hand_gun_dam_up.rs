//! Command skill 127: attack and ranged hit bonus with a gun in the right hand.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f64};
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const MIN_ATKS: [i32; 6] = [0, 30, 35, 40, 45, 50];
const FIELDS: [(&str, Field); 4] = [
    ("HandGunDamUp_min_atk1", |s| &mut s.min_atk1_skill),
    ("HandGunDamUp_min_atk2", |s| &mut s.min_atk2_skill),
    ("HandGunDamUp_min_atk3", |s| &mut s.min_atk3_skill),
    ("HandGunDamUp_hit_ranged", |s| &mut s.hit_ranged_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PCs only: applies the passive "HandGunDamUp", active with a GUN in the right hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = hand(w, s, EquipSlot::RightHand) == Some(ItemType::GUN);
    apply_passive(w, s, arg, "HandGunDamUp", on, start, end);
}

/// The hit bonus: floor of `hit_ranged * (0.01 * (lv + 1)) + lv`, the product and sum computed in f32.
fn hit(hit_ranged: u16, lv: u8) -> i32 {
    let v = f32::from(hit_ranged) * (0.01f32 * f32::from(u16::from(lv) + 1)) + f32::from(lv);
    cast_i32_f64(f64::from(v).floor())
}

/// Sets min_atk1-3 to `MIN_ATKS[lv]` and hit_ranged to `hit(lv)`.
// intentional: `=` instead of `+=` overwrites what earlier contributors added to these fields (client-visible
// atk/hit, bounded by the refresh order)
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = level(c);
    // a level past the table leaves the stats unchanged
    let Some(&atk) = MIN_ATKS.get(usize::from(lv)) else { return };
    let Ok(x) = w.actor_mut(a) else { return };
    let h = hit(x.status.hit_ranged, lv);
    for (i, &(k, f)) in FIELDS.iter().enumerate() {
        let v = if i < 3 { atk } else { h };
        c.set_var(k, v);
        *f(&mut x.status) = cast_i16(v);
    }
}

/// Subtracts the stored values.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    /// Expected values, h 100/200/300: lv1 3/5/7, lv2 5/8/11, lv3 7/11/15, lv4 9/13/19, lv5 11/17/23.
    #[test]
    fn hand_gun_dam_up_trace() {
        traced(&mut SkillFixture::new(), 127, 1, "HandGunDamUp", false);
        let want = [[3, 5, 7], [5, 8, 11], [7, 11, 15], [9, 13, 19], [11, 17, 23]];
        for (lv, row) in (1u8..=5).zip(want) {
            for (h, v) in [100u16, 200, 300].into_iter().zip(row) {
                assert_eq!(hit(h, lv), v, "lv {lv} h {h}");
            }
        }
    }

    /// An earlier min_atk1 contribution of 7 is overwritten (30, not 37) and lost after the end.
    #[test]
    fn hand_gun_dam_up_assigns_instead_of_adding() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.min_atk1_skill = 7;
        }
        forced(&mut fx, 127, 1, "HandGunDamUp", start, end);
        assert_eq!(st(&fx, pc).min_atk1_skill, 30);
        additions::remove(&mut fx.t.w, pc, "HandGunDamUp");
        assert_eq!(st(&fx, pc).min_atk1_skill, 0);
    }
}
