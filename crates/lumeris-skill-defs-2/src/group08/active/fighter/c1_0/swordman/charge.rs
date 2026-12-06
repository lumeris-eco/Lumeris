//! Swordman skill Charge: a shield charge that pushes the target back.
//! Registered ids: 2120.

use lumeris_db::global::AttackType;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::kit::common::has_weapon;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

/// Needs a shield in the left hand, else -5.
// A non-PC caster has no inventory and passes.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let Ok(p) = w.pc(s) else { return 0 };
    let shield = p
        .inventory
        .equipment(EquipSlot::LeftHand)
        .is_some_and(|i| i.base_data(&lumeris_db::data::gd().items.items).item_type == ItemType::SHIELD);
    if shield { 0 } else { -5 }
}

/// The SKILL packet names the caster; needs a weapon; BLOW, one physical attack at `1.0+0.3*lv`, `push_back(2)`.
/// RNG: [physical attack draws] → [`push_back` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if let Some(a) = w.resolve(s) {
        arg.d_actor = a.actor.actor_id.0;
    }
    if !has_weapon(w, s) {
        return;
    }
    arg.attack_type = AttackType::Blow as u8;
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, 1f32 + 0.3f32 * f32::from(lv));
    push_back(w, s, d, 2);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn charge_mob_caster_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2120, mob, pc, 1);
        assert_eq!(arg.d_actor, fx.t.w.actor(mob).expect("mob").actor_id.0);
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Phys { n: 1, atk_bonus, .. } if (atk_bonus - 1.3).abs() < 1e-6));
        assert_eq!(t[1..], [Tr::PushBack { n: 2 }]);
    }

    #[test]
    fn charge_try_cast_no_shield() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2120, pc, mob, 1).0, -5);
    }
}
