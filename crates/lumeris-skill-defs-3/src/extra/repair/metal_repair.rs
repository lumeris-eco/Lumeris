//! Metal Repair: a skill with no effect of its own.
//! Registered ids: 2078.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Does nothing; it is registered so the cast pipeline takes the handler branches (no "no handler" warning, no
/// `affected_actors = [d]`). RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::sunflower::passive_str::tests::{run, try_};

    #[test]
    fn metal_repair_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(try_(&mut fx, 2078, pc, Some(pc)), 0);
        let arg = run(&mut fx, 2078, pc, pc, 1);
        assert!(arg.affected_actors.is_empty());
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
