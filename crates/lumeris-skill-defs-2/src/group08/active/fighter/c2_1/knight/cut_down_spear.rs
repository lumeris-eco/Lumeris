//! Knight spear sweep: pushes back and hits a two-row shape in front of the caster.
//! Registered ids: 2245.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::damage::{DefType, physical_attack_5};
use lumeris_map_core::combat::skill_util::{check_dem_right_equip, is_equipment_right, push_back};
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::swordman::cut_down::{Cell, shape_targets};

const TABLE: [&[Cell]; 8] = [
    &[(1, -1, 2), (0, -1, 2), (-1, -1, 2), (2, -2, 2), (1, -2, 2), (0, -2, 2), (-1, -2, 2), (-2, -2, 2)],
    &[(-1, 0, 2), (0, -1, 2), (-2, -2, 2), (-2, -1, 2), (-2, 0, 2)],
    &[(-1, 1, 2), (-1, 0, 2), (-1, -1, 2), (-2, 2, 2), (-2, 1, 2), (-2, 0, 2), (-2, -1, 2), (-2, -2, 2)],
    &[(-1, 0, 2), (0, 1, 2), (-2, 2, 2), (-2, 1, 2), (-2, 0, 2)],
    &[(1, 1, 2), (0, 1, 2), (-1, 1, 2), (2, 2, 2), (1, 2, 2), (0, 2, 2), (-1, 2, 2), (-2, 2, 2)],
    &[(1, 0, 2), (0, 1, 2), (2, 2, 2), (2, 1, 2), (2, 0, 2)],
    &[(1, 1, 2), (1, 0, 2), (1, -1, 2), (2, 2, 2), (2, 1, 2), (2, 0, 2), (2, -1, 2), (2, -2, 2)],
    &[(1, 0, 2), (0, -1, 2), (2, -2, 2), (2, -1, 2), (2, 0, 2)],
];

/// SPEAR or a DEM PARTS_STAB, else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if is_equipment_right(w, s, &[ItemType::SPEAR]) || check_dem_right_equip(w, s, ItemType::PARTS_STAB) {
        0
    } else {
        -5
    }
}

/// Each kept target of the facing shape (area 200, R=2) is pushed back 2 cells, then
/// `physical_attack_5(Def, Neutral, 0, 1.9+0.3*lv, set_atk, 0, double_hate)`. RNG: [`push_back` draws, same cell
/// only, per target] → [`physical_attack_5` draws per target].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let hit = shape_targets(w, s, 200, 2, &TABLE);
    for &t in &hit {
        push_back(w, s, t, 2);
    }
    let f = 1.9f32 + 0.3f32 * f32::from(lv);
    physical_attack_5(w, s, &hit, arg, DefType::Def, Element::Neutral, 0, f, true, 0f32, true);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// Facing east: the mob one cell east is pushed, then hit by `physical_attack_5` at 2.2 Neutral.
    #[test]
    fn cut_down_spear_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        proc_only(&mut fx, 2245, pc, mob, 1);
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Area { r: 200, .. }));
        let phys = t.iter().find(|x| matches!(x, Tr::Phys { .. }));
        assert!(
            matches!(phys, Some(Tr::Phys { n: 1, element: 0, atk_bonus, overload: 5, .. }) if (atk_bonus - 2.2).abs() < 1e-6)
        );
    }

    #[test]
    fn cut_down_spear_try_cast_no_spear() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2245, pc, mob, 1).0, -5);
    }
}
