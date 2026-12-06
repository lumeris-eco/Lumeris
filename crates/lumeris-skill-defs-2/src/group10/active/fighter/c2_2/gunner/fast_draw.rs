//! Gunner skill Fast Draw: a quick single shot.
//! Registered ids: 2285.
//!
//! Also holds the weapon checks shared by the gun and spear skills of this group.

use lumeris_db::data::gd;
use lumeris_db::item::{ContainerType, EquipSlot, ItemType};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::prelude::*;

/// `(item_type, stack, slot)` of the item in a PC's equipped `slot`.
pub(crate) fn hand(w: &World, pc: ActorKey, slot: EquipSlot) -> Option<(ItemType, u16, u32)> {
    let it = w.pc(pc).ok()?.inventory.equipment(slot)?;
    Some((it.base_data(&gd().items.items).item_type, it.stack, it.slot))
}

/// The weapon check of these skills: a non-PC passes; a PC needs a RIGHT_HAND whose type is in `types` or any item in
/// RIGHT_HAND2 (tested only when RIGHT_HAND is equipped).
pub(crate) fn rh_ok(w: &World, s: ActorKey, types: &[ItemType]) -> bool {
    let Ok(p) = w.pc(s) else { return true };
    hand(w, s, EquipSlot::RightHand)
        .is_some_and(|(t, ..)| types.contains(&t) || !p.inventory.get_container(ContainerType::RightHand2).is_empty())
}

pub(crate) use lumeris_skill::kit::common::weapon_element;

/// Requires a valid attack target and a GUN/DUALGUN (not RIFLE) or an RH2 item, else -5.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let valid = d.is_some_and(|d| check_valid_attack_target(w, s, d));
    if valid && rh_ok(w, s, &[ItemType::GUN, ItemType::DUALGUN]) { 0 } else { -5 }
}

/// One `physical_attack_1` on `d`, k `1.4+0.2·lv`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.4f32 + 0.2f32 * f32::from(lv);
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, cast};

    #[test]
    fn fast_draw_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2285, 1, pc, mob), -5);
        assert_eq!(cast(&mut fx, 2285, 1, pc, pc), -5, "self is no valid target");
    }

    /// `proc` alone (as after a passed `try_cast`): physical k 1.6 at lv 1.
    #[test]
    fn fast_draw_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (s, d) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2285, 1, s, d);
        fx.t.step(|w| proc(w, s, d, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 1.4f32 + 0.2f32, def_type: 0, overload: 1 }]);
        fx.rng_args();
    }
}
