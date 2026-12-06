//! Command skill 2413: a stab that can stiffen the target.
//! Registered ids: 2413.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

/// Always castable; `proc` checks the target.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Arg type Attack, attack type STAB; one physical attack on `d` with the weapon element at `0.5+lv`; then
/// `rnd(0, 99) < 20*lv` → 7 s stiff. RNG: [`physical_attack_1` draws] → one stiff roll.
// security: `try_cast` does not check the target, so a hostile target is required here; otherwise the skill would hit
// or debuff the caster or a friendly PC.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !lumeris_map_core::combat::skill_util::check_valid_attack_target(w, s, d) {
        return;
    }
    let factor = 0.5f32 + 1.0f32 * f32::from(lv);
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Stab as u8;
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    if w.rnd(0, 99) < 20 * i32::from(lv) {
        let b = stiff(w, arg.skill.clone(), d, 7000);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn wild_dance_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().into_iter().chain([19]));
        let mob = fx.mob;
        assert_eq!(fx.cast(entry(2413), fx.pc, mob, 1), 0);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(fx.trace(), [phys_tr(1, 1.5, 1), Tr::Apply { name: "Stiff".into(), target: mob, life: 7000 }]);
    }
}
