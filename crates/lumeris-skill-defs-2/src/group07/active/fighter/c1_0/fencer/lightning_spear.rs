//! Fencer skill LightningSpear: a single weapon-element thrust.
//! Registered ids: 2138.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1(d, weapon element, 1.1+0.2*lv)`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.1f32 + 0.2f32 * f32::from(lv);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{phys, phys_draws, run, tc};

    /// lv 1: one physical attack, k 1.3.
    #[test]
    fn lightning_spear_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 2138, 1, pc, mob), 0);
        fx.script(phys_draws());
        run(&mut fx, 2138, 1, pc, mob);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys(1, 1.1 + 0.2, 1)]);
        fx.check_clean("2138 lv1");
    }
}
