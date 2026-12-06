//! Magic Reflection: a marker buff that the damage code checks by name.
//! Registered ids: 3313, 7651.

use lumeris_map_core::combat::additions;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::buff;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies "MagicReflect" to `d` for 120000 ms with empty handlers (the damage code checks the name). No random
/// draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, d, buff(arg, "MagicReflect", 120000, Default::default()));
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    #[test]
    fn a_reflection_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        for id in [3313, 7651] {
            assert_eq!(cast(&mut fx, id, 1, pc, pc), 0);
            assert_eq!(fx.trace(), [apply("MagicReflect", pc, 120_000)]);
        }
        assert!(fx.rng_args().is_empty());
    }
}
