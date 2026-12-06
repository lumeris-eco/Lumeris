//! Swordman skill Iai2: the second draw slash of the Iai combo.
//! Registered ids: 2201.

use lumeris_skill::kit::common::has_weapon;
use lumeris_skill::prelude::*;

use super::iai::iai_proc;

/// -5 without a weapon.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if has_weapon(w, s) { 0 } else { -5 }
}

/// `iai_proc(1.2, combo 2202)`. RNG: [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    iai_proc(w, s, d, arg, lv, 1.2f32, Some(2202));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn iai2_mob_caster_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2201, mob, pc, 2);
        assert!(matches!(fx.trace()[..], [Tr::Phys { n: 1, atk_bonus, .. }] if (atk_bonus - 1.8).abs() < 1e-6));
    }

    #[test]
    fn iai2_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2201, pc, mob, 1).0, -5);
    }
}
