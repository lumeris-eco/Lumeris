//! Machinery skill 2423: Robot Spark Ball, a random volley of four shots per target in range.
//! Registered ids: 2423.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::prelude::*;

use super::robot_amobm::robot;
use super::robot_salvo_fire::volley;
use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

const RANGE: [i16; 6] = [0, 600, 600, 600, 700, 700];
const TIMES: [usize; 6] = [0, 4, 4, 4, 4, 4];

/// Castable only with a robot pet out; otherwise -54.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if robot(w, s) { 0 } else { -54 }
}

/// One `physical_attack_2` over the volley (4 entries per target) with the weapon element and factor
/// `0.65 + 0.1 * lv`. RNG: one `rnd(0, count - 1)` per pick → [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 0.65f32 + 0.1f32 * f32::from(lv);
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

    /// lv 5: 4 picks `rnd(0, 3)` on the fixture mob.
    #[test]
    fn robot_spark_ball_lv5_trace() {
        let mut fx = SkillFixture::new();
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        fx.script([3, 3, 0, 0].into_iter().chain(PHYS.repeat(4)));
        assert_eq!(fx.cast(entry(2423), fx.pc, fx.mob, 5), 0);
        assert_eq!(fx.rng_args()[..4], [(0, 3); 4]);
        assert_eq!(fx.trace()[1], Tr::Phys { n: 4, element: 0, atk_bonus: 1.15, def_type: 0, overload: 2 });
        fx.check_clean("2423");
    }

    #[test]
    fn robot_spark_ball_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2423), fx.pc, fx.mob, 1), -54);
    }
}
