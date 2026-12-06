//! Soul Taker skill 3374: Mega Dark Blaze, instant dark area magic around the caster.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::SkillList;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::learned;

/// -25 while possessing.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if w.pc(s).is_ok_and(|p| p.possession_target > 0) { -25 } else { 0 }
}

/// `factor = 2 + 2 * lv` (+`2.5 + 0.5 * max_lv(3310)`, `skills2_1` or dual); the valid attack targets of
/// `area(s, 550, false)` take dark magic. RNG: the `magic_attack_6` draws per target.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 2.0f32 + 2.0 * f32::from(lv);
    if let Some(m) = learned(w, s, 3310, SkillList::Skills2_1) {
        factor += 2.5 + 0.5 * f32::from(m);
    }
    let list = area::targets(w, s, s, 550, false);
    magic_attack_6(w, s, &list, arg, Element::Dark, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    #[test]
    fn mega_dark_blaze_try_cast_possessing() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3374, 1, pc, pc), 0);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.possession_target = 9;
        }
        assert_eq!(tc(&mut fx, 3374, 1, pc, pc), -25);
    }

    /// lv 3 PC: factor 8 on the mob.
    #[test]
    fn mega_dark_blaze_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3374, 3, pc, mob), 0);
        let tr = fx.trace();
        assert!(matches!(tr[0], Tr::Area { center: (10050, 10050), r: 550, .. }));
        assert_eq!(tr[1], Tr::Magic { n: 1, element: Element::Dark as u8, k: 8.0 });
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean("3374");
    }
}
