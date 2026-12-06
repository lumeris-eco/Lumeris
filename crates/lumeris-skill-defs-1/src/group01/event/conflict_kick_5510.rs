//! Event skill 5510: conflict kick.
//! Registered ids: 5510.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1(s, d, Neutral, 2.0)`.
/// RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    physical_attack_1(w, s, d, arg, Element::Neutral, 2f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::event::normal_attack_2265::tests::phys_draws;
    use crate::group01::reg::ROWS;

    #[test]
    fn conflict_kick_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws());
        let e = ROWS.iter().find(|e| e.id == 5510).expect("5510 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.mob, 1), 0);
        assert_eq!(fx.rng_args().len(), 6);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 2.0, def_type: 0, overload: 1 }]);
        fx.check_clean("5510");
    }
}
