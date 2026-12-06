//! Cabalist skill 2229: Grim Reaper, a dark strike that drains life.
//! Registered ids: 2229.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::{DefType, physical_attack_5};
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::effect;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; lv 1..5: `physical_attack_5` on `[d]` with Def, Dark, factor `1.75 + 0.35 * lv`, life drain 0.1; lv 6:
/// show-effect 5236 on `d` from the caster, delay 500, then `[d, d, d]` with Def, Dark, factor 2.0, life drain 0.6.
/// RNG: [physical attack draws] (three hits at lv 6).
// at lv 6 the effect needs a PC caster; any other caster does nothing
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.attack_type = AttackType::Blow as u8;
    if lv == 6 {
        if w.pc(s).is_err() {
            return;
        }
        effect(w, s, d, 5236);
        arg.delay = 500;
        physical_attack_5(w, s, &[d, d, d], arg, DefType::Def, Element::Dark, 0, 2.0, false, 0.6, false);
    } else {
        let factor = 1.75f32 + 0.35f32 * f32::from(lv);
        physical_attack_5(w, s, &[d], arg, DefType::Def, Element::Dark, 0, factor, false, 0.1, false);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    fn phys(n: usize, k: f32) -> Tr {
        Tr::Phys { n, element: Element::Dark as u8, atk_bonus: k, def_type: 0, overload: 5 }
    }

    #[test]
    fn grim_reaper_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 2229, 1, pc, Some(mob)), 0);
        fx.script(PHYS);
        let a = run(&mut fx, 2229, 1, pc, mob);
        fx.rng_args();
        assert_eq!(a.attack_type, AttackType::Blow as u8);
        assert_eq!(fx.trace().first(), Some(&phys(1, 1.75f32 + 0.35f32)));
    }

    /// lv 6: three hits on the same target.
    #[test]
    fn grim_reaper_lv6_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([6, 10, 40, 17, 0, 6, 10, 40, 17, 50, 0, 6, 10, 40, 17, 50, 0, 6000]);
        let a = run(&mut fx, 2229, 6, pc, mob);
        fx.rng_args();
        // `proc` sets delay 500, then the physical attack overwrites it
        assert_eq!(a.delay, 2000);
        assert_eq!(fx.trace().first(), Some(&phys(3, 2.0)));
    }

    /// A mob caster at lv 6 does nothing.
    #[test]
    fn grim_reaper_lv6_non_pc_caster_fix() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        run(&mut fx, 2229, 6, mob, pc);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
