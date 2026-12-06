//! HolyLight: single-target holy magic (x1.5).
//! Registered ids: 27052.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Valid d → `magic_attack_1(d, Holy, 1.5)`. RNG: the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if check_valid_attack_target(w, s, d) {
        magic_attack_1(w, s, d, arg, Element::Holy, 1.5);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr, try_};

    /// One PC→mob magic attack entry on the fixture: matk `next(0, 0)`, weapon wear.
    pub(crate) const MAG: [i32; 2] = [0, 6000];

    /// A single-target magic row: PC→mob hits once with `k`, PC→self (not valid) does nothing.
    pub(crate) fn single_magic(id: u32, k: f32) {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, id, pc, Some(mob)), 0);
        run(&mut fx, id, pc, mob, 1);
        assert_eq!(tr(&mut fx), [Tr::Magic { n: 1, element: Element::Holy as u8, k }]);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean(&id.to_string());
        run(&mut fx, id, pc, pc, 1);
        assert!(tr(&mut fx).is_empty());
    }

    #[test]
    fn holy_light_trace() {
        single_magic(27052, 1.5);
    }
}
