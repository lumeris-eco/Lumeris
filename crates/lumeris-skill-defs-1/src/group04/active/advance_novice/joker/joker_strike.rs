//! Joker skill: joker strike, a multi-hit physical attack on one target.
//! Registered ids: 2483.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use crate::group04::partner::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `arg_type` Attack, `{0,2,3,4,6,8,10}[lv]` hits on d, factor `{0,1.8,2.2,2.6,3.0,3.4}[lv]`, `delay_rate` 4.5,
/// weapon element. RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.arg_type = SkillArgType::Attack;
    // intentional: a level past the tables ends the skill here
    let Some(&factor) = [0.0f32, 1.8, 2.2, 2.6, 3.0, 3.4].get(usize::from(lv)) else { return };
    let Some(&times) = [0usize, 2, 3, 4, 6, 8, 10].get(usize::from(lv)) else { return };
    let dest = vec![d; times];
    arg.delay_rate = 4.5;
    let e = welem(w, s);
    physical_attack_2(w, s, &dest, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    use super::*;

    /// lv 5: 8 hits of k 3.4 on the mob, `delay_rate` 4.5.
    #[test]
    fn joker_strike_trace() {
        let mut fx = SkillFixture::new();
        let mut draws = Vec::new();
        for _ in 0..8 {
            draws.extend(PHYS_PC_MOB);
        }
        fx.script(draws);
        let (_, arg) = fcast!(fx, 2483, pc, mob, 5);
        fx.rng_args();
        assert_eq!(arg.delay_rate, 4.5);
        assert_eq!(fx.trace()[0], Tr::Phys { n: 8, element: Element::Neutral as u8, atk_bonus: 3.4, def_type: 0, overload: 2 });
    }

    /// lv 1: 2 hits of k 1.8.
    #[test]
    fn joker_strike_lv1() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        fcast!(fx, 2483, pc, mob, 1);
        assert_eq!(fx.trace()[0], Tr::Phys { n: 2, element: Element::Neutral as u8, atk_bonus: 1.8, def_type: 0, overload: 2 });
    }
}
