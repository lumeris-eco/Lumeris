//! Stryder skill Pillage Act: a physical attack on the enemies around the caster.
//! Registered ids: 2551.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The valid attack targets within 200 of the caster take `physical_attack_2(list, weapon element,
/// {0,0.5,3,8,13,18}[lv])`; nothing is stolen. RNG: [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&factor) = [0.0f32, 0.5, 3.0, 8.0, 13.0, 18.0].get(usize::from(lv)) else { return };
    let list: Vec<_> = area::area(w, s, 200, false).into_iter().filter(|&a| check_valid_attack_target(w, s, a)).collect();
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{phys, phys_draws, run, tc};

    /// lv 2: the adjacent mob, one physical attack k 3.0.
    #[test]
    fn pillage_act_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 2551, 2, pc, pc), 0);
        fx.script(phys_draws());
        run(&mut fx, 2551, 2, pc, pc);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys(1, 3.0, 2)]);
        fx.check_clean("2551 lv2");
    }
}
