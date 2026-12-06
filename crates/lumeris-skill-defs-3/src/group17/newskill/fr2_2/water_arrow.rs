//! Water Arrow: a Water arrow shot; level 6 also freezes.
//! Registered ids: 2145.

use lumeris_map_core::combat::additions::{self, concrete::freeze};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::pc_arrow_down;
use lumeris_skill::prelude::*;

/// `check_pc_bow_and_arrow` for one arrow (shared with `wind_arrow`).
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    super::wind_arrow::try_cast(w, s, d, arg)
}

/// One arrow down; `f = 1.3 + 0.2 * lv`; level 6: f = 3.5 and `freeze` for 3 s first; Water `physical_attack_1` with
/// `f`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_arrow_down(w, s, 1);
    let mut f = 1.3f32 + 0.2f32 * f32::from(lv);
    if lv == 6 {
        f = 3.5;
        let b = freeze(w, arg.skill.clone(), d, 3000);
        additions::apply(w, d, b);
    }
    physical_attack_1(w, s, d, arg, Element::Water, f);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn water_arrow_lv1_trace() {
        super::super::wind_arrow::tests::check(2145, 1, 2, 1.3f32 + 0.2f32);
    }

    #[test]
    fn water_arrow_lv6_freeze_first() {
        let mut fx = SkillFixture::new();
        fx.script(MOB_PHYS);
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 2145, mob, pc, 6);
        let t = fx.trace();
        assert_eq!(t[0], Tr::Apply { name: "Frozen".into(), target: pc, life: 3000 });
        assert!(t.iter().any(|x| matches!(x, Tr::Phys { atk_bonus, .. } if *atk_bonus == 3.5)));
        fx.check_clean("2145 lv6");
    }
}
