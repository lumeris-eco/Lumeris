//! Earth Arrow: an arrow shot; level 6 also turns the target to stone.
//! Registered ids: 2146.

use lumeris_map_core::combat::additions::{self, concrete::stone};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::pc_arrow_down;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::weapon_element;

/// `check_pc_bow_and_arrow` for one arrow (shared with `wind_arrow`).
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    super::wind_arrow::try_cast(w, s, d, arg)
}

/// One arrow down; `physical_attack_1` with the weapon element and factor 1.3 + 0.2 * lv; level 6 then applies Stone
/// 3 s. RNG: [`physical_attack_1` draws].
// intentional: level 6 hits with the plain formula factor (2.5, no raised level-6 factor), then adds Stone
// (client-visible)
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_arrow_down(w, s, 1);
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, 1.3f32 + 0.2f32 * f32::from(lv));
    if lv == 6 {
        let b = stone(w, arg.skill.clone(), d, 3000);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn earth_arrow_lv1_trace() {
        super::super::wind_arrow::tests::check(2146, 1, 0, 1.3f32 + 0.2f32);
    }

    /// Level 6: the hit uses 1.3 + 1.2, then Stone.
    #[test]
    fn earth_arrow_lv6_stone_after_hit() {
        let mut fx = SkillFixture::new();
        fx.script(MOB_PHYS);
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 2146, mob, pc, 6);
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Phys { atk_bonus, .. } if atk_bonus == 1.3f32 + 0.2f32 * 6.0));
        assert_eq!(t.last(), Some(&Tr::Apply { name: "Stone".into(), target: pc, life: 3000 }));
        fx.check_clean("2146 lv6");
    }
}
