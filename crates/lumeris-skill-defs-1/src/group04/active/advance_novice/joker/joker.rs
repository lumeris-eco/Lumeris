//! Joker: auto-casts the follow-up skill that fits the caster's weapons.
//! Registered ids: 2566.

use lumeris_db::actor::Actor;
use lumeris_db::data::gd;
use lumeris_db::item::{ContainerType, EquipSlot, ItemType};
use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC with a sword, axe, hammer or spear in the right hand and an item in `RightHand2` auto-casts 2562 (the
/// two-weapon form); with an empty right hand 2560 (the unarmed form); otherwise nothing. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(Actor::Pc(pc)) = w.resolve(s).map(|a| &a.actor) else { return };
    let inv = &pc.inventory;
    match inv.equipment(EquipSlot::RightHand) {
        Some(item) => {
            let t = item.base_data(&gd().items.items).item_type;
            let two = matches!(t, ItemType::SWORD | ItemType::AXE | ItemType::HAMMER | ItemType::SPEAR);
            if two && !inv.get_container(ContainerType::RightHand2).is_empty() {
                arg.auto_cast.push(create_auto_cast_info(2562, lv, 0, 0xFF, 0xFF));
            }
        }
        None => arg.auto_cast.push(create_auto_cast_info(2560, lv, 0, 0xFF, 0xFF)),
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group04::partner::partner_support_skills::common::fcast;

    /// An unarmed PC auto-casts 2560 at the cast level; a partner caster does nothing.
    #[test]
    fn joker_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (_, arg) = fcast!(fx, 2566, pc, mob, 3);
        assert!(fx.rng_args().is_empty());
        let got: Vec<_> = arg.auto_cast.iter().map(|i| (i.skill_id, i.level, i.delay, i.x, i.y)).collect();
        assert_eq!(got, [(2560, 3, 0, 0xFF, 0xFF)]);
        let (_, arg) = fcast!(fx, 2566, partner, mob, 3);
        assert!(arg.auto_cast.is_empty());
    }
}
