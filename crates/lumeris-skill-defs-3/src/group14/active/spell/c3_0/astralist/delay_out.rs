//! Delay Out: a marker buff that the cast-delay code checks by name.
//! Registered ids: 3372.

use lumeris_map_core::combat::additions;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::buff;

/// The caster already holds "DelayOut" → -30.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "DelayOut") {
        -30
    } else {
        0
    }
}

/// Applies the marker buff "DelayOut" to the caster for 10000 ms (the cast-delay code checks the name). No random
/// draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, buff(arg, "DelayOut", 10000, Default::default()));
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    #[test]
    fn delay_out_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3372, 1, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("DelayOut", pc, 10_000)]);
        assert_eq!(cast(&mut fx, 3372, 1, pc, mob), -30);
        assert!(fx.rng_args().is_empty());
    }
}
