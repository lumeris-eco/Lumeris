//! Follow-up of the Royal Dealer skill Straight Flush: a random number of stab hits on the target.
//! Registered ids: 2518.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Adds `d` to the target list while its length is below `rnd(min, max)`, with `min = {0,1,2,4,6,6}[lv]` and
/// `max = {0,4,6,8,10,10}[lv]`; stab, delay rate 9, `physical_attack_2(list, weapon element, 1+0.1*lv)`.
/// RNG: one `rnd(min, max)` per loop test (hits + 1 draws) → [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.1f32 * f32::from(lv);
    // intentional: a level past the table ends the skill here
    let (Some(&min), Some(&max)) = ([0, 1, 2, 4, 6, 6].get(usize::from(lv)), [0, 4, 6, 8, 10, 10].get(usize::from(lv))) else {
        return;
    };
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Stab as u8;
    let mut dest = Vec::new();
    // intentional (client-visible): the bound is drawn again on every loop test
    while i32::try_from(dest.len()).unwrap_or(i32::MAX) < w.rnd(min, max) {
        dest.push(d);
    }
    arg.delay_rate = 9.0;
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &dest, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{tc, phys, run};

    /// lv 1: draws 3, 3, 1 → two hits (the third test 2 < 1 fails), then one physical attack on two targets.
    #[test]
    fn straight_flush_seq_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 2518, 1, pc, mob), 0);
        fx.script([3, 3, 1]);
        fx.t.w.rng_test.strict = false;
        let arg = run(&mut fx, 2518, 1, pc, mob);
        assert_eq!(fx.t.w.rng_test.args()[..3], [(1, 4); 3]);
        assert_eq!(fx.trace().first(), Some(&phys(2, 1.1, 2)));
        assert_eq!((arg.attack_type, arg.delay_rate), (AttackType::Stab as u8, 9.0));
    }
}
