//! HartHeal: Traveler area heal around the target.
//! Registered ids: 23001.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::world::spatial::get_round_area_actors;
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every actor within 300 of d (no filter) gets `magic_attack_6(weapon element, -1)`, i.e. a heal.
/// RNG: [magic attack draws].
// intentional: there is no attack-target filter, so enemies are healed too
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = w.resolve(d).map(|a| (a.actor.x, a.actor.y)) else { return };
    let list = get_round_area_actors(w, map_id, x, y, 300, false);
    let e = weapon_element(w, s);
    magic_attack_6(w, s, &list, arg, e, -1.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;

    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    /// Around the PC: PC, mob and partner are all in range and all healed (one Magic of 3, k -1). With no ally
    /// filter the enemy mob is healed too.
    #[test]
    fn hart_heal_trace_edge_heals_enemies() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, a) = cast(&mut fx, 23001, pc, pc, 1);
        assert_eq!(r, 0);
        assert!(matches!(fx.trace()[0], Tr::Magic { n: 3, element: 0, k: -1.0 }));
        assert!(a.affected_actors.contains(&mob));
    }
}
