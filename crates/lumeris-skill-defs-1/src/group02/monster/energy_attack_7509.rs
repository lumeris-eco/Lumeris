//! Monster skill Energy Attack: single-target neutral magic.
//! Registered ids: 7509.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One Neutral `magic_attack_1` on `d`, factor 1.1. RNG: only the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Neutral, 1.1);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// PC → fixture mob, one magic attack: matk `rnd(0, 0)`, then the PC's weapon-wear `rnd(0, 6000)` = no wear.
    pub(crate) fn magic_case(id: u32, e: Element, k: f32) {
        let mut fx = SkillFixture::new();
        fx.script([0, 6000]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, id, pc, mob, 1);
        assert_eq!(fx.trace().first(), Some(&Tr::Magic { n: 1, element: e as u8, k }));
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean(&id.to_string());
    }

    #[test]
    fn energy_attack_trace() {
        magic_case(7509, Element::Neutral, 1.1);
    }
}
