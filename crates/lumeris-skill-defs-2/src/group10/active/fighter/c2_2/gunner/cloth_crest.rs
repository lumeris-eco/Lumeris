//! Gunner skill Cloth Crest: a five-bullet stab shot.
//! Registered ids: 2419.

use lumeris_db::global::AttackType;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::check_pc_gun_and_bullet;
use lumeris_map_core::item::delete_item;
use lumeris_skill::prelude::*;

use super::fast_draw::{hand, weapon_element};

const NUMDOWN: u16 = 5;

/// Requires a gun and 5 bullets: -5 / -35 / -56, else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_gun_and_bullet(w, s, i32::from(NUMDOWN))
}

/// A PC with a gun and at least 5 bullets deletes one bullet 5 times (5 item packets); `attack_type = STAB`; one
/// `physical_attack_1` on `d`, k `0.5+2.5·lv`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let gun = hand(w, s, EquipSlot::RightHand).is_some_and(|(t, ..)| matches!(t, ItemType::GUN | ItemType::DUALGUN | ItemType::RIFLE));
    if gun && let Some((ItemType::BULLET, stack, slot)) = hand(w, s, EquipSlot::LeftHand) && stack >= NUMDOWN {
        for _ in 0..NUMDOWN {
            delete_item(w, s, slot, 1, false);
        }
    }
    arg.attack_type = AttackType::Stab as u8;
    let factor = 0.5f32 + 2.5f32 * f32::from(lv);
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, cast, run};

    #[test]
    fn cloth_crest_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2419, 1, pc, mob), -5);
    }

    /// lv 2 without a gun: no bullet use, STAB, physical k 5.5.
    #[test]
    fn cloth_crest_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = run(&mut fx, 2419, 2, pc, mob);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 0.5f32 + 2.5f32 * 2.0, def_type: 0, overload: 1 }]);
        assert_eq!(arg.attack_type, AttackType::Stab as u8);
        fx.rng_args();
    }
}
