//! Maestro skill Robot Laser: a heavy single-target shot from the riding robot, with a cooldown.
//! Registered ids: 2524.

use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::great_master::has_robot;

/// -30 on cooldown ("RobotLaser"), -54 without a robot pet.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "RobotLaser") {
        -30
    } else if has_robot(w, s) {
        0
    } else {
        -54
    }
}

/// `physical_attack_1(d, weapon element, 8*lv)`, then the cooldown marker buff "RobotLaser" of `35000-5000*lv` ms on
/// `s`. RNG: [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 8.0 * f32::from(lv);
    let lifetime = 35000 - 5000 * i32::from(lv);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
    additions::apply(w, s, default_buff(arg.skill.clone(), "RobotLaser", lifetime, lifetime, Default::default()));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{entry, phys, phys_draws, run};

    #[test]
    fn robot_laser_try_cast_without_robot() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2524), fx.pc, fx.mob, 1), -54);
    }

    /// lv 2: physical attack k 16, then the 25 s cooldown marker; a cast on cooldown is -30.
    #[test]
    fn robot_laser_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws());
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2524, 2, pc, mob);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys(1, 16.0, 1), Tr::Apply { name: "RobotLaser".into(), target: pc, life: 25000 }]);
        assert_eq!(fx.cast(entry(2524), pc, mob, 2), -30);
        fx.check_clean("2524 lv2");
    }
}
