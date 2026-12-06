//! Warlock skill Mag Slow: a zero-damage hit that may slow the target.
//! Registered ids: 3140.

use lumeris_map_core::combat::additions::concrete::move_speed_down;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;
use crate::group11::active::spell::c1_0::warlock::mag_stu::mag_status;

/// `(rate, lifetime)` by level 1..5.
const TABLE: [(i32, i32); 5] = [(50, 6000), (50, 7000), (50, 8000), (50, 9000), (50, 10000)];

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    cvat_try_cast(w, s, d)
}

/// `mag_status` with SlowFoot (MoveSpeedDown).
/// RNG: the magic-attack draws, then one `rnd(0, 99)` for the apply roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    mag_status(w, s, d, arg, lv, DefaultAdditions::SlowFoot, &TABLE, move_speed_down);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    /// lv 1: the zero-factor hit, flag NONE, roll 0 < 50 applies MoveSpeedDown 6000 ms.
    #[test]
    fn mag_slow_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([MAG.as_slice(), &[0]].concat());
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, arg) = cast(&mut fx, 3140, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(arg.flag.first(), Some(&0));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "MoveSpeedDown".into(), target: mob, life: 6000 }), "{tr:?}");
        assert!(additions::has(&fx.t.w, mob, "MoveSpeedDown"));
    }

    /// A roll of 99 fails; level 6 has rate 0 and draws nothing.
    #[test]
    fn mag_slow_miss_and_lv6() {
        let mut fx = SkillFixture::new();
        fx.script([MAG.as_slice(), &[99]].concat());
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3140, pc, mob, 1);
        fx.rng_args();
        assert!(!additions::has(&fx.t.w, mob, "MoveSpeedDown"));
        fx.script(MAG);
        proc_only(&mut fx, 3140, pc, mob, 6);
        assert_eq!(fx.rng_args().len(), 2);
    }

    #[test]
    fn mag_slow_try_cast() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_only(&mut fx, 3140, pc, Some(pc), 1), -14);
    }
}
