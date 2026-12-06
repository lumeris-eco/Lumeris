//! Dark Sun: a water magic attack around the caster.
//! Registered ids: 5520.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Valid targets within 100 of the caster take `magic_attack_6` with Water and factor 1.5.
/// RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 100, false);
    magic_attack_6(w, s, &list, arg, Element::Water, 1.5f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[test]
    fn dark_sun_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 6000]);
        let e = ROWS.iter().find(|e| e.id == 5520).expect("5520 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.mob, 1), 0);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Magic { n: 1, element: Element::Water as u8, k: 1.5 }), "{tr:?}");
    }
}
