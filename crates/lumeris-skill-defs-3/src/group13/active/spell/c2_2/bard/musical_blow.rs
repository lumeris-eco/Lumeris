//! Musical Blow: single-target holy magic damage.
//! Registered ids: 2367.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

use super::change_music::strings;

/// Needs a string instrument (`strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// Holy magic on `d`, factor 2.2 + 0.2 * lv. Random draws: those of `magic_attack_1`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Holy, 2.2f32 + 0.2f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    #[test]
    fn musical_blow_lv3_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2367, pc, mob, 3).0, -5);
        give_strings(&mut fx);
        fx.script(MAG);
        assert_eq!(cast(&mut fx, 2367, pc, mob, 3).0, 0);
        assert_eq!(fx.trace()[0], magic(1, Element::Holy, 2.2f32 + 0.2f32 * 3.0));
        assert_eq!(fx.rng_args().len(), 2);
        fx.check_clean("2367");
    }
}
