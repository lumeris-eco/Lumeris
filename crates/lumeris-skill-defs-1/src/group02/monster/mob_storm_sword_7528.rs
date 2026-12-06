//! Monster skill Mob Storm Sword: physical hit around the caster.
//! Registered ids: 7528.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_2` with the caster's `weapon_element()`, factor 4.0, on the valid targets within 150 of the
/// caster. RNG: only the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(e) = w.actor(s).map(|a| a.weapon_element()) else { return };
    let list = targets(w, s, s, 150, false);
    physical_attack_2(w, s, &list, arg, e, 4.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group02::monster::phalanx_7529::tests::mob_area;

    #[test]
    fn mob_storm_sword_trace() {
        let (fx, tr) = mob_area(7528, &[], None);
        assert_eq!(tr, [Tr::Phys { n: 2, element: 0, atk_bonus: 4.0, def_type: 0, overload: 2 }]);
        fx.rng_args();
    }
}
