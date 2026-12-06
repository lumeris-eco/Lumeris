//! Pet skill: heals the target by a share of the caster's max HP.
//! Registered ids: 2066.

use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A negative fixed attack of `-(s.max_hp*0.02*lv)` (cast to u32 first), a heal of d based
/// on the caster's max HP. RNG: [`fix_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let max_hp = w.resolve(s).map_or(0, |a| a.actor.max_hp);
    let hp = cast_u32_f32(max_hp as f32 * 0.02f32 * f32::from(lv));
    let element = weapon_element(w, s);
    fix_attack_1(w, s, d, arg, element, -(hp as f32));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 2, caster max HP 1000: a 40 HP heal.
    #[test]
    fn pet_meditatioon_lv2_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").max_hp = 1000;
        proc_only(&mut fx, 2066, pc, pc, 2);
        assert_eq!(fx.trace()[0], Tr::Fix { dmg: -40 });
    }
}
