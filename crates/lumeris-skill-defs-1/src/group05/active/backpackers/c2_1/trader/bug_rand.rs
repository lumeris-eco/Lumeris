//! Trader skill 2394: a bag flurry that hits the target a random number of times.
//! Registered ids: 2394.

use lumeris_db::item::{ContainerType, ItemType};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, is_equipment_right};
use lumeris_skill::prelude::*;

const MIN_TIMES: [usize; 5] = [1, 1, 1, 2, 2];
const MAX_TIMES: [usize; 5] = [2, 2, 3, 3, 3];

/// Needs a HANDBAG in the right hand or a non-empty RIGHT_HAND2, else -5; then `d` must be a valid attack target
/// (`check_valid_attack_target`), else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let rh2 = w.pc(s).is_ok_and(|p| !p.inventory.get_container(ContainerType::RightHand2).is_empty());
    if !(is_equipment_right(w, s, &[ItemType::HANDBAG]) || rh2) {
        return -5;
    }
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// `times` is `MIN_TIMES[lv]` when `rnd(0, 1)` gives 0, else `MAX_TIMES[lv]`; then `physical_attack_2` on `times`
/// copies of `d` with k `1.5+0.2*lv`. RNG: one `rnd(0, 1)` (inclusive: 0 or 1) → [`physical_attack_2` draws per hit].
// The tables have 5 entries indexed by level, so lv 5 uses the last entry (index 4).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.5f32 + 0.2f32 * f32::from(lv);
    let i = usize::from(lv).min(MIN_TIMES.len() - 1);
    let times = if w.rnd(0, 1) == 0 { MIN_TIMES[i] } else { MAX_TIMES[i] };
    let dest = vec![d; times];
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &dest, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 3: draw 0 → min[3] = 2 hits on the mob with k 2.1.
    #[test]
    fn bug_rand_lv3_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([0].into_iter().chain(PHYS).chain(PHYS));
        proc(&mut fx, 2394, pc, mob, 3);
        assert_eq!(fx.rng_args().first(), Some(&(0, 1)));
        assert_eq!(fx.trace(), [physl(2, 1.5f32 + 0.2f32 * 3.0)]);
        fx.check_clean("2394 lv3");
    }

    /// lv 5 uses the last table entry, index 4 (draw 0 → 2 hits).
    #[test]
    fn bug_rand_lv5_does_not_crash() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([0].into_iter().chain(PHYS).chain(PHYS));
        proc(&mut fx, 2394, pc, mob, 5);
        fx.rng_args();
        assert_eq!(fx.trace(), [physl(2, 1.5f32 + 0.2f32 * 5.0)]);
    }

    /// No HANDBAG and an empty RIGHT_HAND2: -5.
    #[test]
    fn bug_rand_try_cast_needs_bag() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2394, pc, mob, 1).0, -5);
    }
}
