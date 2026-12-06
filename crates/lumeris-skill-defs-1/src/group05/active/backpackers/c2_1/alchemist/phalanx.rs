//! Alchemist skill 2118: Phalanx, an area stiffen plus physical hit.
//! Registered ids: 2118.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{check_dem_right_equip, is_equipment_right};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

const LIFETIMES: [i32; 6] = [0, 5000, 5000, 6000, 6000, 7000];

/// Needs an AXE in the right hand or a DEM PARTS_BLOW, else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if is_equipment_right(w, s, &[ItemType::AXE]) || check_dem_right_equip(w, s, ItemType::PARTS_BLOW) { 0 } else { -5 }
}

/// Valid targets within 150 of the caster (`area::targets`); each gets `stiff(LIFETIMES[lv])` without a resist
/// roll (bosses too); then `physical_attack_2(list, 0.55+0.25*lv)`. RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 0.55f32 + 0.25f32 * f32::from(lv);
    // a level above 5 has no lifetime entry: nothing happens
    let Some(&life) = LIFETIMES.get(usize::from(lv)) else { return };
    let list = area::targets(w, s, s, 150, false);
    for &act in &list {
        let b = stiff(w, arg.skill.clone(), act, life);
        additions::apply(w, act, b);
    }
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use lumeris_skill::prelude::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 (`proc` only): the mob in range gets Stiff(5000) with no draw, then a physical attack k 0.8 over the list.
    #[test]
    fn phalanx_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        proc(&mut fx, 2118, pc, mob, 1);
        assert_eq!(fx.rng_args().len(), PHYS.len());
        assert_eq!(
            fx.trace(),
            [Tr::Area { center: PC_POS, r: 150, n: 2 }, apply("Stiff", mob, 5000), physl(1, 0.55f32 + 0.25f32)]
        );
        fx.check_clean("2118 lv1");
    }

    /// The fixture PC holds no axe and is no DEM: -5.
    #[test]
    fn phalanx_try_cast_needs_axe() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2118, pc, mob, 1).0, -5);
    }
}
