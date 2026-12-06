//! Gunner skill Charge Shot: a shot that pushes the target back and stiffens it.
//! Registered ids: 2287.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_pc_gun_and_bullet, pc_bullet_down, push_back};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

/// Requires a gun and a bullet (`check_pc_gun_and_bullet`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_gun_and_bullet(w, s, 1)
}

/// Spends one bullet; `arg_type = Attack`; one `physical_attack_1` on `d` at the weapon element, k `1.1+0.1·lv`;
/// `push_back(d, 3)`; a 3000 ms stiff without a roll. RNG: [`physical_attack_1` draws].
// security: a hostile target is required, so the skill never hits or stiffens the caster or a friendly PC.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !lumeris_map_core::combat::skill_util::check_valid_attack_target(w, s, d) {
        return;
    }
    pc_bullet_down(w, s, 1);
    let factor = 1.1f32 + 0.1f32 * f32::from(lv);
    arg.arg_type = SkillArgType::Attack;
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    push_back(w, s, d, 3);
    let b = stiff(w, arg.skill.clone(), d, 3000);
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn charge_shot_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2287, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&phys_tr(1, 1.1f32 + 0.1f32, 1)));
        assert!(tr.contains(&Tr::PushBack { n: 3 }));
        assert_eq!(tr.last(), Some(&Tr::Apply { name: "Stiff".into(), target: mob, life: 3000 }));
    }

    #[test]
    fn charge_shot_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2287), fx.pc, fx.mob, 1), -5);
    }
}
