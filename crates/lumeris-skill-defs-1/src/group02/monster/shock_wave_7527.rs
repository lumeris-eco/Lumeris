//! Monster skill Shock Wave: physical hit on players, pets and partners around the caster.
//! Registered ids: 7527.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_2` with the caster's `weapon_element()`, factor 1.5, on the valid PC, PET and PARTNER targets
/// within 200 of the caster. RNG: only the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(e) = w.actor(s).map(|a| a.weapon_element()) else { return };
    let mut list = targets(w, s, s, 200, false);
    list.retain(|&a| w.resolve(a).is_some_and(|x| matches!(x.actor.actor_type(), ActorType::Pc | ActorType::Pet | ActorType::Partner)));
    physical_attack_2(w, s, &list, arg, e, 1.5);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group02::monster::phalanx_7529::tests::mob_area;

    /// PC and partner pass the type filter: one physical attack, factor 1.5, over both.
    #[test]
    fn shock_wave_trace() {
        let (fx, tr) = mob_area(7527, &[], None);
        assert_eq!(tr, [Tr::Phys { n: 2, element: 0, atk_bonus: 1.5, def_type: 0, overload: 2 }]);
        fx.rng_args();
    }
}
