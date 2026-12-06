//! The reaper's level-5 follow-up of Summon Death: dark magic around the target, then the reaper vanishes.
//! Registered ids: 3329.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::sum_death4::vanish;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The valid attack targets within 300 of `d` take dark magic, factor 7.0; then a mob caster vanishes.
/// Random draws: those of `magic_attack_6`, per target.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, d, 300, true);
    magic_attack_6(w, s, &list, arg, Element::Dark, 7.0);
    vanish(w, s);
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    #[test]
    fn sum_death6_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1());
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3329, 1, pc, mob);
        assert!(fx.trace().contains(&magic(1, Element::Dark, 7.0)));
        assert_eq!(fx.rng_args().len(), 2);
    }
}
