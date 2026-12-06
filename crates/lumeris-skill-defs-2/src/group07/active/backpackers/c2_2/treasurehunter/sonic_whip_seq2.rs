//! Treasure Hunter skill 2432: the last step of Sonic Whip, a slash that pushes the target back.
//! Registered ids: 2432.

use lumeris_db::global::AttackType;
use lumeris_db::item::ItemType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{SkillList, check_valid_attack_target, is_equipment_right, lvmax, push_back};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::weapon_remove::right_hand2;

/// -5 unless a rope **and** nothing in RIGHT_HAND2; -14 for an invalid target.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if !is_equipment_right(w, s, &[ItemType::ROPE]) || right_hand2(w, s) {
        return -5;
    }
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// `0.1 * lv(992)` for a PC caster that has whip mastery 992 (third-job or dual-job list); 0 otherwise.
pub(crate) fn whip_mastery(w: &World, s: ActorKey) -> f32 {
    let l = w.pc(s).map_or(0, |p| lvmax(p, 992, &[SkillList::Skills3]));
    if l > 0 { 0.1f32 * f32::from(l) } else { 0.0 }
}

/// Valid target only: `f = 0.3 + 0.25 * lv (+ 0.1 * lv(992))`, Attack, SLASH, `push_back(s, d, 4)`, `delay_rate`
/// 4.5, one `physical_attack_1` with the weapon element and `f`.
/// RNG: [`push_back` draws when on the caster's cell] → [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !check_valid_attack_target(w, s, d) {
        return;
    }
    let factor = 0.3f32 + 0.25f32 * f32::from(lv) + whip_mastery(w, s);
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Slash as u8;
    push_back(w, s, d, 4);
    arg.delay_rate = 4.5;
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{entry, phys, phys_draws, run};

    #[test]
    fn sonic_whip_seq2_try_cast_no_rope() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2432), fx.pc, fx.mob, 1), -5);
    }

    /// lv 1: k 0.55, push back 4 before the physical attack, SLASH and `delay_rate` 4.5 on the arg.
    #[test]
    fn sonic_whip_seq2_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws());
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = run(&mut fx, 2432, 1, pc, mob);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::PushBack { n: 4 }, phys(1, 0.3 + 0.25, 1)]);
        assert_eq!((arg.attack_type, arg.delay_rate), (AttackType::Slash as u8, 4.5));
        fx.check_clean("2432 lv1");
    }

    /// An invalid target (the caster itself): nothing.
    #[test]
    fn sonic_whip_seq2_invalid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 2432, 1, pc, pc);
        assert!(fx.trace().is_empty());
    }
}
