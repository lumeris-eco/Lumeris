//! Royal Dealer skill Straight Flush: a stab attack that chains into its follow-up (2518) while the target lives.
//! Registered ids: 2517.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_2` on `d` (three times at lv 5, once otherwise), weapon element, factor `1+0.1*lv`; stab, delay
/// rate 4.5. `d` still alive → auto-cast 2518 (same level, after 2000 ms). RNG: [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.1f32 * f32::from(lv);
    let number = if lv == 5 { 3 } else { 1 };
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Stab as u8;
    let dest = vec![d; number];
    arg.delay_rate = 4.5;
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &dest, arg, element, factor);
    if w.actor(d).is_ok_and(|a| a.hp > 0) {
        arg.auto_cast.push(create_auto_cast_info(2518, lv, 2000, 0xFF, 0xFF));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{tc, phys, phys_draws, run};

    /// lv 1: one hit, k 1.1, stab / 4.5, the mob survives → auto-cast 2518 lv 1 after 2000 ms.
    #[test]
    fn straight_flush_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 2517, 1, pc, mob), 0);
        fx.script(phys_draws());
        let arg = run(&mut fx, 2517, 1, pc, mob);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys(1, 1.1, 2)]);
        assert_eq!((arg.attack_type, arg.delay_rate), (AttackType::Stab as u8, 4.5));
        let ac: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect();
        assert_eq!(ac, [(2518, 1, 2000)]);
        fx.check_clean("2517 lv1");
    }

    /// lv 5: the target three times in one physical attack.
    #[test]
    fn straight_flush_lv5_three_hits() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        fx.t.w.rng_test.strict = false;
        run(&mut fx, 2517, 5, pc, mob);
        assert_eq!(fx.trace().first(), Some(&phys(3, 1.5, 2)));
    }
}
