//! Monster skill 7709: drains MP and SP around the caster.
//! Registered ids: 7709.

use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within 500 of the caster drops to 1 MP and 1 SP, with an `HpmpspUpdate` broadcast.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    for act in area::area(w, s, 500, false) {
        if !check_valid_attack_target(w, s, act) {
            continue;
        }
        if let Ok(a) = w.actor_mut(act) {
            (a.mp, a.sp) = (1, 1);
            broadcast(w, EventType::HpmpspUpdate, None, act, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC and partner drop to 1 MP / 1 SP; the caster keeps its own.
    #[test]
    fn mob_coma_stun_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        for k in [mob, pc, partner] {
            if let Ok(a) = fx.t.w.actor_mut(k) {
                (a.mp, a.sp) = (50, 50);
            }
        }
        fx.script([]);
        cast(&mut fx, 7709, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        let mpsp = |k| fx.t.w.actor(k).map(|a| (a.mp, a.sp));
        assert_eq!([mpsp(pc), mpsp(partner), mpsp(mob)], [Ok((1, 1)), Ok((1, 1)), Ok((50, 50))]);
        fx.check_clean("7709");
    }
}
