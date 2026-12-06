//! Passive skill 107: sword mastery.
//! Registered ids: 107.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

const FIELDS: [(&str, Field); 7] = [
    ("SwordMastery_max_atk1", |s| &mut s.max_atk1_skill),
    ("SwordMastery_max_atk2", |s| &mut s.max_atk2_skill),
    ("SwordMastery_max_atk3", |s| &mut s.max_atk3_skill),
    ("SwordMastery_min_atk1", |s| &mut s.min_atk1_skill),
    ("SwordMastery_min_atk2", |s| &mut s.min_atk2_skill),
    ("SwordMastery_min_atk3", |s| &mut s.min_atk3_skill),
    ("SwordMastery_hit_melee", |s| &mut s.hit_melee_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>) -> bool {
    matches!(right, Some(ItemType::SWORD | ItemType::RAPIER))
}

/// PCs only; passive "SwordMastery", active with a SWORD or RAPIER in the right hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    apply_passive(w, s, arg, "SwordMastery", on, start, end);
}

/// `A = 5 * lv (+5 at lv 5)` on min/max atk1-3, `H = 2 * lv (+2 at lv 5)` on hit_melee, then change-status to
/// every viewer (sent before the passive recalculates the status).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let atk = 5 * lv + if lv == 5 { 5 } else { 0 };
    let hit = 2 * lv + if lv == 5 { 2 } else { 0 };
    let list: Vec<_> = FIELDS.iter().enumerate().map(|(i, &(k, f))| (k, f, if i < 6 { atk } else { hit })).collect();
    var_stat::start(w, a, c, &list);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

/// Takes the bonuses back off and sends change-status to every viewer.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{forced, inactive, passive_round_trip, st};

    #[test]
    fn sword_mastery_gate() {
        assert!(active(Some(ItemType::SWORD)));
        assert!(active(Some(ItemType::RAPIER)));
        assert!(!active(Some(ItemType::SHORT_SWORD)));
        inactive(&mut SkillFixture::new(), 107, 1, "SwordMastery", |s| s.max_atk1_skill);
    }

    /// lv 5 → atk1-3 min/max +30, hit_melee +12; the PC's client sees a status packet.
    #[test]
    fn sword_mastery_lv5_trace() {
        let mut fx = SkillFixture::new();
        forced(&mut fx, 107, 5, "SwordMastery", start, end);
        let s = st(&fx, fx.pc);
        assert_eq!(
            [s.max_atk2_skill, s.max_atk3_skill, s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill, s.hit_melee_skill],
            [30, 30, 30, 30, 30, 12]
        );
        assert!(!fx.t.sent(fx.sid).is_empty());
        passive_round_trip(&mut fx, "SwordMastery", |s| s.max_atk1_skill, 30);
    }
}
