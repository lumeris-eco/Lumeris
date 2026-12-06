//! Event skill 1605: magic SP.
//! Registered ids: 1605.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `magic_attack_1(s, d, Neutral, 3.0)`. RNG: [`magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Neutral, 3.0f32);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// One PC→mob magic attack on the fixture: MATK roll `rnd(0,0)`, weapon wear `rnd(0,6000)` = 6000 (no wear).
    pub(crate) fn mag_draws() -> Vec<i32> {
        vec![0, 6000]
    }

    #[test]
    fn magic_sp_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag_draws());
        let e = ROWS.iter().find(|e| e.id == 1605).expect("1605 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Neutral as u8, k: 3.0 }, Tr::Remove { name: "Relement".into() }]);
        fx.check_clean("1605");
    }
}
