//! Shaman skill 3041: Land Klug, a single-target Earth spell.
//! Registered ids: 3041.

use lumeris_skill::prelude::*;

use super::fire_bolt::{BOLT, bolt, cvat_try_cast};

/// Needs a valid attack target; see `cvat_try_cast`.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    cvat_try_cast(w, s, d)
}

/// Earth bolt on `d`.
/// RNG: [`magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // level 6 is past the bolt table and does nothing, so there is no level-6 Stone (2500 ms) + effect 4203
    // after the hit
    bolt(w, s, d, arg, lv, Element::Earth, &BOLT);
}

#[cfg(test)]
mod tests {
    use super::super::fire_bolt::fx::*;
    use super::*;

    #[test]
    fn land_klug_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3041, pc, mob, 1).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Earth, 1.15));
        fx.check_clean("3041");
    }

    #[test]
    fn land_klug_try_cast_self_is_invalid() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_only(&mut fx, 3041, pc, Some(pc), 1), -14);
    }

    /// Level 6 is past the table (no Stone 2500 + effect 4203 follow-up): nothing happens.
    #[test]
    fn land_klug_lv6_aborts() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3041, pc, mob, 6);
        assert!(fx.trace().is_empty());
    }
}
