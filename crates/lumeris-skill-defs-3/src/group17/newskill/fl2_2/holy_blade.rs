//! Holy Blade: a Holy slashing hit; level 6 also silences.
//! Registered ids: 2228.

use lumeris_db::global::AttackType;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::{self, concrete::silence};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::check_dem_right_equip;
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::effect_on;

/// A non-PC passes; a PC needs a right-hand SWORD or RAPIER, or a DEM PARTS_BLOW (only with a right-hand item).
fn possible(w: &World, s: ActorKey) -> bool {
    if w.pc(s).is_err() {
        return true;
    }
    match hand(w, s, EquipSlot::RightHand) {
        Some(t) => t == ItemType::SWORD || check_dem_right_equip(w, s, ItemType::PARTS_BLOW) || t == ItemType::RAPIER,
        None => false,
    }
}

/// -5 unless `possible`, else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if possible(w, s) { 0 } else { -5 }
}

/// SLASH Holy `physical_attack_1` with factor 1.3 + 0.3 * lv; level 6: factor 5, Silence 1.5 s and effect 4282 on d
/// before the hit. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !possible(w, s) {
        return;
    }
    arg.attack_type = AttackType::Slash as u8;
    let mut f = 1.3f32 + 0.3f32 * f32::from(lv);
    if lv == 6 {
        f = 5.0;
        let b = silence(w, arg.skill.clone(), d, 1500);
        additions::apply(w, d, b);
        // a non-PC caster shows the effect from d itself, so with a mob caster the Silence, the effect and the hit
        // all still happen
        let src = if w.pc(s).is_ok() { s } else { d };
        effect_on(w, src, d, 4282);
    }
    physical_attack_1(w, s, d, arg, Element::Holy, f);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn holy_blade_try_cast_needs_a_sword() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2228, pc, mob, 1), -5);
    }

    #[test]
    fn holy_blade_mob_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MOB_PHYS);
        let (mob, pc) = (fx.mob, fx.pc);
        let a = proc_only(&mut fx, 2228, mob, pc, 1);
        assert_eq!(a.attack_type, AttackType::Slash as u8);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 5, atk_bonus: 1.3f32 + 0.3f32, def_type: 0, overload: 1 }]);
        assert_eq!(fx.rng_args().len(), 4);
        fx.check_clean("2228");
    }

    /// A non-PC caster at level 6: Silence, effect and hit all happen.
    #[test]
    fn holy_blade_edge_non_pc_lv6() {
        let mut fx = SkillFixture::new();
        fx.script(MOB_PHYS);
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 2228, mob, pc, 6);
        let t = fx.trace();
        assert_eq!(t[0], Tr::Apply { name: "Silence".into(), target: pc, life: 1500 });
        assert!(t.iter().any(|x| matches!(x, Tr::Phys { atk_bonus, .. } if *atk_bonus == 5.0)));
        fx.check_clean("2228 lv6");
    }
}
