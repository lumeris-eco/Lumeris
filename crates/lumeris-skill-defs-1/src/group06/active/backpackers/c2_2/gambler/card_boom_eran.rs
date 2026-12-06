//! Gambler skill: card boomerang (single physical hit).
//! Registered ids: 2374.

use lumeris_db::item::{ContainerType, ItemType};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, is_equipment_right};
use lumeris_skill::prelude::*;

use super::skill_break::weapon_element;

/// The card and rope checks of this group: the right hand holds `ty`, or `ContainerType::RightHand2` is not
/// empty (the caster must be a PC).
pub(crate) fn right_or_hand2(w: &World, s: ActorKey, ty: ItemType) -> bool {
    is_equipment_right(w, s, &[ty]) || w.pc(s).is_ok_and(|p| !p.inventory.get_container(ContainerType::RightHand2).is_empty())
}

/// A card (or anything in `RightHand2`) else -5; a valid attack target else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if !right_or_hand2(w, s, ItemType::CARD) {
        return -5;
    }
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// `physical_attack_1` on `d` with the weapon element, factor `1.0 + 0.05 * lv`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.05f32 * f32::from(lv);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::data::gd;
    use lumeris_db::item::Item;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    /// Something in `RightHand2` passes the weapon checks of this group.
    pub(crate) fn hand2(fx: &mut SkillFixture) {
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            let _ = p.inventory.add_item(ContainerType::RightHand2, Item { id: 1, stack: 1, ..Item::default() }, &gd().items.items);
        }
    }

    #[test]
    fn card_boom_eran_lv5_trace() {
        let mut fx = SkillFixture::new();
        hand2(&mut fx);
        fx.script(PHYS);
        assert_eq!(fx.cast(entry(2374), fx.pc, fx.mob, 5), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 1.0f32 + 0.05f32 * 5.0, def_type: 0, overload: 1 }]);
        fx.check_clean("2374");
    }

    #[test]
    fn card_boom_eran_try_cast_no_card() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2374), fx.pc, fx.mob, 1), -5);
    }

    #[test]
    fn card_boom_eran_try_cast_invalid_target() {
        let mut fx = SkillFixture::new();
        hand2(&mut fx);
        fx.script([]);
        assert_eq!(fx.cast(entry(2374), fx.pc, fx.pc, 1), -14);
    }
}
