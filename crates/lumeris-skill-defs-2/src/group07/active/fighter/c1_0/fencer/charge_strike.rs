//! Fencer skill ChargeStrike: a blow that pushes the target back.
//! Registered ids: 2121.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c3_0::maestro::waste_throwing::check_possible;

/// -5 without a weapon in the right hand or the second right-hand slot.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if check_possible(w, s) { 0 } else { -5 }
}

/// Runs the weapon check again (non-PCs pass); BLOW, `physical_attack_1(d, weapon element, 1.1+0.6*lv)`, then
/// `push_back(s, d, 2)`. RNG: [`physical_attack_1` draws] → [`push_back` draws when on the caster's cell].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !check_possible(w, s) {
        return;
    }
    arg.attack_type = AttackType::Blow as u8;
    let factor = 1.1f32 + 0.6f32 * f32::from(lv);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
    push_back(w, s, d, 2);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{phys, phys_draws, run, tc};

    #[test]
    fn charge_strike_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 2121, 1, pc, mob), -5);
    }

    /// lv 1 from the mob caster (non-PCs pass): physical attack k 1.7 then push back 2, BLOW.
    #[test]
    fn charge_strike_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fx.t.w.rng_test.strict = false;
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = run(&mut fx, 2121, 1, mob, pc);
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&phys(1, 1.1 + 0.6, 1)));
        assert_eq!(tr.last(), Some(&Tr::PushBack { n: 2 }));
        assert_eq!(arg.attack_type, AttackType::Blow as u8);
    }

    /// PC caster without a weapon: the check in `proc` fails, nothing happens.
    #[test]
    fn charge_strike_pc_without_weapon_does_nothing() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws());
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2121, 1, pc, mob);
        assert!(fx.trace().is_empty());
    }
}
