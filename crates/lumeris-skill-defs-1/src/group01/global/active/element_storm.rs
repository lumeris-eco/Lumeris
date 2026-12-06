//! Element Storm: an element magic attack around the cast cell.
//! Registered ids: 3013, 3025, 3036, 3049.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _element: Element) -> i32 {
    0
}

/// Valid targets within 250 of the cast cell take `magic_attack_6` with element E and factor `1.5 + 0.5 * level`.
/// No ground skill actor is placed. RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, element: Element) {
    let factor = 1.5f32 + 0.5f32 * f32::from(lv);
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let list = area::targets_xy(w, s, x, y, 250);
    magic_attack_6(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// 3013 (Fire) lv 3 on the mob's cell: one target, factor 3.0.
    #[test]
    fn element_storm_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 6000]);
        let e = ROWS.iter().find(|e| e.id == 3013).expect("3013 registered");
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(3013, 3, pc, mob);
        // the mob's cell in 8-bit map coordinates (fixture map 256x256)
        (arg.x, arg.y) = (229, 27);
        assert_eq!(area::ground(&fx.t.w, pc, &arg), Some(lumeris_skill::testkit::MOB_POS));
        assert_eq!((e.try_cast)(fx.w(), pc, Some(mob), &mut arg), 0);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 3));
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Magic { n: 1, element: Element::Fire as u8, k: 3.0 }), "{tr:?}");
    }
}
