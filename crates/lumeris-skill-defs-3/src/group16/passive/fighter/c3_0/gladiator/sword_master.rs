//! Gladiator skill 982: Sword Master, attack, hit and critical bonus with a sword or axe.
//!
//! Also holds the third-job master handler body shared with `spear_master` and `dealer_skill`.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const ATK: [(&str, Field); 6] = [
    ("max_atk1", |s| &mut s.max_atk1_skill),
    ("max_atk2", |s| &mut s.max_atk2_skill),
    ("max_atk3", |s| &mut s.max_atk3_skill),
    ("min_atk1", |s| &mut s.min_atk1_skill),
    ("min_atk2", |s| &mut s.min_atk2_skill),
    ("min_atk3", |s| &mut s.min_atk3_skill),
];

/// The keys and fields of a third-job master: `{prefix}_max_atk1..min_atk3`, `{prefix}_{hit}`, `{prefix}_cri`.
fn fields(prefix: &str, hit: (&str, Field)) -> Vec<(String, Field)> {
    let cri: (&str, Field) = ("cri", |s| &mut s.cri_skill);
    ATK.iter().chain([&hit, &cri]).map(|&(k, f)| (format!("{prefix}_{k}"), f)).collect()
}

/// Start body: `atk` on max/min atk1-3, `hit` on the hit field, `cri` on cri, in that order, then `ChangeStatus` to
/// every viewer (before the passive's `calc_status`).
pub(crate) fn master_start(w: &mut World, a: ActorKey, c: &mut AdditionCore, prefix: &str, hit_f: (&str, Field), v: [i32; 3]) {
    let [atk, hit, cri] = v;
    let fs = fields(prefix, hit_f);
    let val = |i| match i {
        0..=5 => atk,
        6 => hit,
        _ => cri,
    };
    let list: Vec<_> = fs.iter().enumerate().map(|(i, (k, f))| (k.as_str(), *f, val(i))).collect();
    var_stat::start(w, a, c, &list);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

/// End body: subtracts the stored values, then broadcasts `ChangeStatus`.
pub(crate) fn master_end(w: &mut World, a: ActorKey, c: &mut AdditionCore, prefix: &str, hit_f: (&str, Field)) {
    let fs = fields(prefix, hit_f);
    let list: Vec<_> = fs.iter().map(|(k, f)| (k.as_str(), *f)).collect();
    var_stat::end(w, a, c, &list);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

pub(crate) const HIT_MELEE: (&str, Field) = ("hit_melee", |s| &mut s.hit_melee_skill);

/// `-14` unless the right hand holds an AXE or SWORD (never consulted for a passive).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if is_equipment_right(w, s, &[ItemType::AXE, ItemType::SWORD]) { 0 } else { -14 }
}

fn active(right: Option<ItemType>) -> bool {
    matches!(right, Some(ItemType::SWORD | ItemType::AXE))
}

/// A PC caster applies the passive "SwordMaster" on `d`, active with a SWORD or AXE in the caster's right hand.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    apply_passive(w, d, arg, "SwordMaster", on, start, end);
}

/// atk `15 + 15 * lv`, hit_melee `10 + 6 * lv`, cri `3 * lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    master_start(w, a, c, "SwordMaster", HIT_MELEE, [15 + 15 * lv, 10 + 6 * lv, 3 * lv]);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    master_end(w, a, c, "SwordMaster", HIT_MELEE);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::status::Status;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, traced, try_};

    pub(crate) fn f(s: &Status) -> [i16; 9] {
        [
            s.max_atk1_skill,
            s.max_atk2_skill,
            s.max_atk3_skill,
            s.min_atk1_skill,
            s.min_atk2_skill,
            s.min_atk3_skill,
            s.hit_melee_skill,
            s.hit_ranged_skill,
            s.cri_skill,
        ]
    }

    /// lv 5: atk +90, hit_melee +40, cri +15; the viewers get `ChangeStatus`.
    #[test]
    fn sword_master_trace() {
        assert!(active(Some(ItemType::SWORD)) && active(Some(ItemType::AXE)) && !active(Some(ItemType::RAPIER)));
        let mut fx = SkillFixture::new();
        traced(&mut fx, 982, 5, "SwordMaster", false);
        round_trip(982, 5, "SwordMaster", (start, end), f, [90, 90, 90, 90, 90, 90, 40, 0, 15]);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::forced(&mut fx, 982, 1, "SwordMaster", start, end);
        assert!(!fx.t.sent(fx.sid).is_empty());
        assert_eq!(f(&crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::st(&fx, pc))[0], 30);
    }

    #[test]
    fn sword_master_try_cast_needs_axe_or_sword() {
        assert_eq!(try_(&mut SkillFixture::new(), 982, 1), -14);
    }
}
