//! The reaper's level-1 follow-up of Summon Death: one physical hit.
//! Registered ids: 3325.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Neutral physical attack on `d`, factor 1.5. Random draws: those of `physical_attack_1`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    physical_attack_1(w, s, d, arg, Element::Neutral, 1.5);
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    #[test]
    fn sum_death2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3325, 1, pc, mob);
        assert!(matches!(fx.trace().first(), Some(Tr::Phys { .. })));
        assert_eq!(fx.rng_args().len(), 6);
    }
}
