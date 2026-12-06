//! The reaper's level-2 follow-up of Summon Death: physical damage around the reaper.
//! Registered ids: 3326.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The valid attack targets within 100 of the caster take a neutral physical attack, factor 4.0.
/// Random draws: those of `physical_attack_2`, per target.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 100, true);
    physical_attack_2(w, s, &list, arg, Element::Neutral, 4.0);
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// Around the PC: only the mob is attackable.
    #[test]
    fn sum_death3_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        let a = run(&mut fx, 3326, 1, pc, mob);
        assert_eq!(a.affected_actors, [mob]);
        assert_eq!(fx.rng_args().len(), 6);
    }
}
