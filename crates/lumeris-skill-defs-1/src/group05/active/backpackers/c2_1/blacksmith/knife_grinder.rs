//! Blacksmith skill 2194: knife grinder, a max-atk buff for bladed weapons.
//! Registered ids: 2194.

use lumeris_db::data::gd;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const LIFETIMES: [i32; 4] = [0, 30000, 40000, 60000];

const FIELDS: [(&str, var_stat::Field); 3] = [
    ("KnifeGrinder_max_atk1", |s| &mut s.max_atk1_skill),
    ("KnifeGrinder_max_atk2", |s| &mut s.max_atk2_skill),
    ("KnifeGrinder_max_atk3", |s| &mut s.max_atk3_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Only a PC `d` with a SHORT_SWORD, SWORD or RAPIER in the right hand gets the "KnifeGrinder" buff for
/// `LIFETIMES[lv]` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(pc) = w.pc(d) else { return };
    let right = pc.inventory.equipment(EquipSlot::RightHand).map(|it| it.base_data(&gd().items.items).item_type);
    if !matches!(right, Some(ItemType::SHORT_SWORD | ItemType::SWORD | ItemType::RAPIER)) {
        return;
    }
    // a level above 3 has no lifetime entry: nothing happens
    let Some(&lifetime) = LIFETIMES.get(usize::from(lv)) else { return };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "KnifeGrinder", lifetime, lifetime, beh));
}

/// max_atk1..3 +30, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let list: Vec<_> = FIELDS.iter().map(|&(k, f)| (k, f, 30)).collect();
    var_stat::start(w, a, c, &list);
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Takes the +30 back, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// No blade in the right hand (and a mob target): nothing happens, no draw.
    #[test]
    fn knife_grinder_needs_a_blade() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2194, pc, pc, 1).0, 0);
        cast(&mut fx, 2194, pc, mob, 1);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2194 lv1");
    }

    /// The start handler adds 30 to max_atk1..3 and the end takes it back.
    #[tokio::test(start_paused = true)]
    async fn knife_grinder_buff_symmetry() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let beh = FnBehavior { start: Some(super::start), end: Some(super::end), ..Default::default() };
        fx.t.step(|w| additions::apply(w, pc, default_buff(None, "KnifeGrinder", 30000, 30000, beh)));
        assert_eq!(status(&fx, pc).max_atk3_skill, 30);
        fx.t.advance(30_001).await;
        assert_eq!(status(&fx, pc).max_atk3_skill, 0);
    }
}
