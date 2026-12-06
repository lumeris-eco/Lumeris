//! Machinery skill 2327: Robot Salvo Fire, a missile volley spread at random over the targets in range.
//! Registered ids: 2327.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{count_item, take_item};
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

use super::robot_amobm::{MISSILE, robot};
use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

const RANGE: [i16; 6] = [0, 600, 600, 600, 700, 700];
const TIMES: [usize; 6] = [0, 6, 6, 7, 7, 8];

/// Needs a robot pet (else -54) and a missile, which is consumed (0); without a missile -57.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if !robot(w, s) {
        return -54;
    }
    if count_item(w, s, MISSILE) > 0 {
        take_item(w, s, MISSILE, 1);
        return 0;
    }
    -57
}

/// The valid targets within `range` of `s`, each listed `times` times; then `count` picks of
/// `list[rnd(0, count - 1)]`. RNG: one `rnd(0, count - 1)` per pick (inclusive, so every entry can be picked).
pub(crate) fn volley(w: &mut World, s: ActorKey, range: i16, times: usize) -> Vec<ActorKey> {
    let real: Vec<_> = targets(w, s, s, range, true).into_iter().flat_map(|a| std::iter::repeat_n(a, times)).collect();
    let n = i32::try_from(real.len()).unwrap_or(i32::MAX);
    (0..real.len()).filter_map(|_| real.get(usize::try_from(w.rnd(0, n - 1)).unwrap_or(0)).copied()).collect()
}

/// One `physical_attack_2` over the volley with the weapon element and factor `0.28 + 0.08 * lv`, when anything is
/// in range. RNG: one `rnd` per pick → [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 0.28f32 + 0.08f32 * f32::from(lv);
    // intentional: a level past the range/count tables ends the skill here
    let (Some(&range), Some(&times)) = (RANGE.get(usize::from(lv)), TIMES.get(usize::from(lv))) else { return };
    let list = volley(w, s, range, times);
    if !list.is_empty() {
        let element = weapon_element(w, s);
        physical_attack_2(w, s, &list, arg, element, factor);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    /// lv 1 on the fixture mob: 6 entries, 6 picks `rnd(0, 5)`, 6 hits.
    #[test]
    fn robot_salvo_fire_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2327));
        fx.script([0, 1, 2, 3, 4, 5].into_iter().chain(PHYS.repeat(6)));
        let mut arg = fx.arg(2327, 1, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args()[..6], [(0, 5); 6]);
        assert_eq!(fx.trace()[1], Tr::Phys { n: 6, element: 0, atk_bonus: 0.36, def_type: 0, overload: 2 });
        fx.check_clean("2327");
    }

    #[test]
    fn robot_salvo_fire_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2327), fx.pc, fx.mob, 1), -54);
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        assert_eq!(fx.cast(entry(2327), fx.pc, fx.mob, 1), -57);
    }
}
