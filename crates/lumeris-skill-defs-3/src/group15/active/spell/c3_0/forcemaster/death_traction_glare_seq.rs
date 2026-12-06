//! Force Master skill 3429: the follow-up hit of Death Traction Glare (3428), instant neutral area magic.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `factor = 11.5 + 0.7 * lv` (f32); the valid attack targets of `area(d, 200, true)` take neutral magic.
/// RNG: the `magic_attack_6` draws per target.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 11.5f32 + 0.7 * f32::from(lv);
    let list = area::targets(w, s, d, 200, true);
    arg.affected_actors.clear();
    magic_attack_6(w, s, &list, arg, Element::Neutral, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 1 PC→mob: the mob is the only valid target around itself; factor 12.2; one magic attack entry.
    #[test]
    fn death_traction_glare_seq_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3429, 1, pc, mob), 0);
        let tr = fx.trace();
        assert!(matches!(tr[0], super::Tr::Area { r: 200, .. }));
        assert_eq!(tr[1], super::Tr::Magic { n: 1, element: super::Element::Neutral as u8, k: 11.5 + 0.7 });
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean("3429");
    }
}
