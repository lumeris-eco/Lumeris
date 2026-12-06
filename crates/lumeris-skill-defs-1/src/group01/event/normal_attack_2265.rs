//! Event skill 2265: normal attack.
//! Registered ids: 2265.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1(s, d, Neutral, 1.5)`.
/// RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    physical_attack_1(w, s, d, arg, Element::Neutral, 1.5f32);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// One PC→mob physical attack on the fixture, in draw order: the hit/avoid/crit/guard rolls land a plain hit,
    /// atk 0..0, weapon wear `rnd(0,6000)` = 6000 (no wear).
    pub(crate) fn phys_draws() -> Vec<i32> {
        vec![6, 10, 40, 17, 0, 6000]
    }

    #[test]
    fn normal_attack_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws());
        let e = ROWS.iter().find(|e| e.id == 2265).expect("2265 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.mob, 1), 0);
        assert_eq!(fx.rng_args().len(), 6);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 1.5, def_type: 0, overload: 1 }]);
        fx.check_clean("2265");
    }
}
