//! Knight strike with a bonus against UNDEAD mobs.
//! Registered ids: 2247.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;
use crate::group08::active::fighter::c2_1::blademaster::behead_skill;

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    behead_skill::try_cast(w, s, d)
}

/// One physical attack at 4.0 on an UNDEAD mob, else 2.0, plus `0.2*lv`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let undead = w.resolve(d).and_then(|a| a.actor.as_mob()?.base_data.as_ref().map(|b| b.mob_type == MobType::UNDEAD));
    let f = if undead == Some(true) { 4f32 } else { 2f32 } + 0.2f32 * f32::from(lv);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, f);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn atk_un_dead_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2247, pc, mob, 1).0, 0);
        fx.rng_args();
        assert!(matches!(fx.trace()[..], [Tr::Phys { n: 1, atk_bonus, .. }] if (atk_bonus - 2.2).abs() < 1e-6));
    }

    #[test]
    fn atk_un_dead_try_cast_invalid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2247, pc, pc, 1).0, -14);
    }
}
