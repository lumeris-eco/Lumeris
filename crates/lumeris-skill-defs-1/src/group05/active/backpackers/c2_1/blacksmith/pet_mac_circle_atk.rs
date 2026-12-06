//! Blacksmith partner skill 6105: the machine partner's circular physical hit.
//! Registered ids: 6105.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Cast by the partner: valid targets within 150 of it (`area::targets`) → `physical_attack_2(list, 1.0*lv)`.
/// RNG: [`physical_attack_2` draws per target].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 * f32::from(lv);
    let list = area::targets(w, s, s, 150, false);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use lumeris_skill::prelude::*;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 PC→mob: the mob (and the partner, not a valid target) in range 150; a physical attack over the mob with
    /// k `1.0f32`.
    #[test]
    fn pet_mac_circle_atk_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 6105, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args().len(), PHYS.len());
        assert_eq!(fx.trace(), [Tr::Area { center: PC_POS, r: 150, n: 2 }, physl(1, 1.0f32)]);
        fx.check_clean("6105 lv1");
    }
}
