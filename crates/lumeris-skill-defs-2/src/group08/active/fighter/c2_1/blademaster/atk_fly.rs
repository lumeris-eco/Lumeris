//! Blademaster strike that hits a boss mob twice.
//! Registered ids: 2236.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill::is_boss_mob;
use lumeris_skill::prelude::*;

use super::behead_skill;
use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    behead_skill::try_cast(w, s, d)
}

/// Physical attack at `1.4+0.2*lv`, 2 hits on a boss mob, else 1; lv 6: 3 hits at 3.0.
/// RNG: [`physical_attack_2` draws per hit].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let boss = w.resolve(d).is_some_and(|a| {
        a.actor.actor_type() == ActorType::Mob
            && a.actor.as_mob().and_then(|m| m.base_data.as_ref()).is_some_and(|b| is_boss_mob(b.mob_type.name()))
    });
    let (times, f) = if lv == 6 { (3, 3f32) } else { (if boss { 2 } else { 1 }, 1.4f32 + 0.2f32 * f32::from(lv)) };
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &vec![d; times], arg, element, f);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn atk_fly_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2236, pc, mob, 1).0, 0);
        fx.rng_args();
        assert!(matches!(fx.trace()[..], [Tr::Phys { n: 1, atk_bonus, .. }] if (atk_bonus - 1.6).abs() < 1e-6));
    }

    #[test]
    fn atk_fly_lv6_three_hits() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2236, pc, mob, 6);
        assert!(matches!(fx.trace()[0], Tr::Phys { n: 3, atk_bonus, .. } if (atk_bonus - 3.0).abs() < 1e-6));
    }

    #[test]
    fn atk_fly_try_cast_invalid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2236, pc, pc, 1).0, -14);
    }
}
