//! Gambler skill: second follow-up hit of the flower card.
//! Registered ids: 2441.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

use super::skill_break::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1` on `d` with the weapon element, factor `3.0 + 0.5 * lv`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 3.0f32 + 0.5f32 * f32::from(lv);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};
    use lumeris_skill::prelude::*;

    #[test]
    fn flower_card_seq2_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2441));
        let mut arg = fx.arg(2441, 3, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 3));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 4.5, def_type: 0, overload: 1 }]);
        fx.check_clean("2441");
    }
}
