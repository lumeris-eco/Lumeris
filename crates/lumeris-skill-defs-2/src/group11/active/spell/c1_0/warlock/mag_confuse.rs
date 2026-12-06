//! Warlock skill Mag Confuse: a zero-damage hit that may confuse the target.
//! Registered ids: 3141.

use lumeris_map_core::combat::additions::{self, concrete::{default_buff, confuse}};
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;
use crate::group11::active::spell::c1_0::warlock::mag_stu::mag_status;

/// `(rate, lifetime)` by level 1..5.
const TABLE: [(i32, i32); 5] = [(20, 6000), (30, 6000), (40, 6000), (50, 6000), (60, 6000)];

/// -30 while the caster has the `"MagConfuse"` marker, else -14 without a valid attack target.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "MagConfuse") {
        return -30;
    }
    cvat_try_cast(w, s, d)
}

/// Puts the 60 s `"MagConfuse"` marker on the caster, then runs `mag_status` with Confuse.
/// RNG: the magic-attack draws, then one `rnd(0, 99)` for the apply roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the 60 s marker buff (no handlers) on the caster comes first
    additions::apply(w, s, default_buff(arg.skill.clone(), "MagConfuse", 60000));
    mag_status(w, s, d, arg, lv, DefaultAdditions::Confuse, &TABLE, confuse);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    /// lv 1: the zero-factor hit, flag NONE, roll 0 < 20 applies Confuse 6000 ms.
    #[test]
    fn mag_confuse_lv1_trace() {
        let mut fx = SkillFixture::new();
        // the marker buff recomputes the PC status first (matk 1..4)
        fx.script([1, 6000, 0]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, arg) = cast(&mut fx, 3141, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(arg.flag.first(), Some(&0));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "Confuse".into(), target: mob, life: 6000 }), "{tr:?}");
        assert!(additions::has(&fx.t.w, mob, "Confuse"));
    }

    /// A roll of 99 fails; level 6 has rate 0 and draws nothing.
    #[test]
    fn mag_confuse_miss_and_lv6() {
        let mut fx = SkillFixture::new();
        fx.script([1, 6000, 99]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3141, pc, mob, 1);
        fx.rng_args();
        assert!(!additions::has(&fx.t.w, mob, "Confuse"));
        fx.script([1, 6000]);
        proc_only(&mut fx, 3141, pc, mob, 6);
        assert_eq!(fx.rng_args().len(), 2);
    }

    #[test]
    fn mag_confuse_try_cast() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_only(&mut fx, 3141, pc, Some(pc), 1), -14);
    }

    /// The caster marker blocks a recast (-30).
    #[test]
    fn mag_confuse_marker_blocks() {
        let mut fx = SkillFixture::new();
        fx.script([1, 6000, 99]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3141, pc, mob, 1);
        fx.rng_args();
        assert!(fx.trace().contains(&Tr::Apply { name: "MagConfuse".into(), target: pc, life: 60000 }));
        assert_eq!(try_only(&mut fx, 3141, pc, Some(mob), 1), -30);
    }
}
