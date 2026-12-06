//! Soul Taker skill 3420: Death Sickle, instant dark area magic around the caster. Skill 8444 is the mob version
//! (`mob_use`).

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// `mob_use` forces lv 5; `factor = 1 + 3 * lv`; the valid attack targets of `area(s, 300, false)` take dark magic.
/// RNG: the `magic_attack_6` draws per target.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 5 } else { lv };
    let factor = 1.0f32 + 3.0 * f32::from(lv);
    let list = area::targets(w, s, s, 300, false);
    magic_attack_6(w, s, &list, arg, Element::Dark, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// 3420 lv 2 PC: factor 7 on the mob next to the caster.
    #[test]
    fn death_sickle_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3420, 2, pc, mob), 0);
        let tr = fx.trace();
        assert!(matches!(tr[0], Tr::Area { center: (10050, 10050), r: 300, .. }));
        assert_eq!(tr[1], Tr::Magic { n: 1, element: Element::Dark as u8, k: 7.0 });
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean("3420");
    }

    /// 8444 (`mob_use`) at lv 1 still uses lv 5: factor 16.
    #[test]
    fn death_sickle_mob_use_forces_lv5() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 8444, 1, pc, mob), 0);
        assert_eq!(fx.trace()[1], Tr::Magic { n: 1, element: Element::Dark as u8, k: 16.0 });
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
    }
}
