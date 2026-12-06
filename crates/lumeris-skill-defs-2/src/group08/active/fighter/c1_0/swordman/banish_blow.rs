//! Swordman skill BanishBlow: a blow that pushes the target back.
//! Registered ids: 2111.

use lumeris_db::global::AttackType;
use lumeris_db::global::PcJob;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::kit::common::has_weapon;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

/// -5 without a weapon.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if has_weapon(w, s) { 0 } else { -5 }
}

/// Needs a weapon; BLOW, one physical attack at `1.2+0.3*lv` (+0.2 for a TATARABE/FARMASIST/RANGER/MERCHANT PC),
/// then `push_back(2)`. RNG: [physical attack draws] → [`push_back` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !has_weapon(w, s) {
        return;
    }
    arg.attack_type = AttackType::Blow as u8;
    let mut f = 1.2f32 + 0.3f32 * f32::from(lv);
    let backpacker = w
        .pc(s)
        .is_ok_and(|p| [PcJob::TATARABE, PcJob::FARMASIST, PcJob::RANGER, PcJob::MERCHANT].contains(&p.job_basic()));
    if backpacker {
        f += 0.2f32;
    }
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, f);
    push_back(w, s, d, 2);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn banish_blow_mob_caster_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2111, mob, pc, 2);
        assert_eq!(arg.attack_type, AttackType::Blow as u8);
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Phys { n: 1, atk_bonus, .. } if (atk_bonus - 1.8).abs() < 1e-6));
        assert_eq!(t[1..], [Tr::PushBack { n: 2 }]);
    }

    #[test]
    fn banish_blow_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2111, pc, mob, 1).0, -5);
    }
}
