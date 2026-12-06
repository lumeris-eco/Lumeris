//! Judex: holy magic (x4) on every valid target within 200 of the target.
//! Registered ids: 27056.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `magic_attack_6(valid targets within 200 of d, Holy, 4)`. RNG: the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let affected = targets(w, s, d, 200, true);
    magic_attack_6(w, s, &affected, arg, Element::Holy, 4.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::holy_light::tests::MAG;
    use crate::sunflower::passive_str::tests::{mob_at, run, tr, try_};

    /// d and a second mob 2 cells east of it are hit (d included); the PC is not a valid target.
    #[test]
    fn judex_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        mob_at(&mut fx, 10350, 10050);
        fx.script(MAG.repeat(2));
        assert_eq!(try_(&mut fx, 27056, pc, Some(mob)), 0);
        let arg = run(&mut fx, 27056, pc, mob, 1);
        assert_eq!(tr(&mut fx), [Tr::Magic { n: 2, element: Element::Holy as u8, k: 4.0 }]);
        assert_eq!(arg.affected_actors.len(), 2);
        assert_eq!(fx.rng_args().len(), 4);
        fx.check_clean("27056");
    }
}
