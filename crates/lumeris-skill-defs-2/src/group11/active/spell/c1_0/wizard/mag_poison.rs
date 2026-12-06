//! Wizard skill Mag Poison: a zero-damage hit that may poison the target.
//! Registered ids: 3135.

use lumeris_map_core::combat::additions::concrete::poison;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;
use crate::group11::active::spell::c1_0::warlock::mag_stu::mag_status;

/// `(rate, lifetime)` by level 1..5.
const TABLE: [(i32, i32); 5] = [(60, 6000), (60, 7000), (60, 8000), (60, 9000), (60, 10000)];

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    cvat_try_cast(w, s, d)
}

/// `mag_status` with Poison.
/// RNG: the magic-attack draws, then one `rnd(0, 99)` for the apply roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    mag_status(w, s, d, arg, lv, DefaultAdditions::Poison, &TABLE, poison);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    /// lv 1: the zero-factor hit, flag NONE, roll 0 < 60 applies Poison 6000 ms.
    #[test]
    fn mag_poison_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([MAG.as_slice(), &[0]].concat());
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, arg) = cast(&mut fx, 3135, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(arg.flag.first(), Some(&0));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "Poison".into(), target: mob, life: 6000 }), "{tr:?}");
        assert!(additions::has(&fx.t.w, mob, "Poison"));
    }

    /// A roll of 99 fails; level 6 has rate 0 and draws nothing.
    #[test]
    fn mag_poison_miss_and_lv6() {
        let mut fx = SkillFixture::new();
        fx.script([MAG.as_slice(), &[99]].concat());
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3135, pc, mob, 1);
        fx.rng_args();
        assert!(!additions::has(&fx.t.w, mob, "Poison"));
        fx.script(MAG);
        proc_only(&mut fx, 3135, pc, mob, 6);
        assert_eq!(fx.rng_args().len(), 2);
    }

    #[test]
    fn mag_poison_try_cast() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_only(&mut fx, 3135, pc, Some(pc), 1), -14);
    }
}
