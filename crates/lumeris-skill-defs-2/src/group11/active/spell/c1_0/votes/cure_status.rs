//! Vates skill Cure Status: removes one named status from the target.
//! Registered ids: 3058, 3060, 3062, 3064, 3066, 3150, 3152, 3154.

use lumeris_map_core::combat::additions;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _addition_name: &'static str) -> i32 {
    0
}

/// Removes `d`'s addition of that name (its end runs when it is active). RNG: none.
// intentional: exact name match, so "SlowFoot" does not cure "MoveSpeedDown"
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8, addition_name: &'static str) {
    if additions::has(w, d, addition_name) {
        additions::remove(w, d, addition_name);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::{freeze, move_speed_down};

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// 3154 cures "Frozen"; 3152 "SlowFoot" leaves "MoveSpeedDown" (exact name match).
    #[test]
    fn cure_status_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| {
            let b = freeze(w, None, mob, 5000);
            additions::apply(w, mob, b);
            let b = move_speed_down(w, None, mob, 5000);
            additions::apply(w, mob, b);
        });
        assert!(additions::has(&fx.t.w, mob, "Frozen"));
        assert_eq!(cast(&mut fx, 3154, pc, mob, 1).0, 0);
        assert!(!additions::has(&fx.t.w, mob, "Frozen"));
        cast(&mut fx, 3152, pc, mob, 1);
        assert!(additions::has(&fx.t.w, mob, "MoveSpeedDown"));
    }

    /// Every registered id removes exactly its own addition name.
    #[test]
    fn cure_status_every_id() {
        let ids = [(3066, "Sleep"), (3060, "Poison"), (3058, "Stun"), (3062, "Silence"), (3150, "Stone"), (3064, "Confuse"), (3152, "SlowFoot"), (3154, "Frozen")];
        for (id, name) in ids {
            let mut fx = SkillFixture::new();
            fx.script([]);
            let (pc, mob) = (fx.pc, fx.mob);
            fx.t.step(|w| additions::apply(w, mob, additions::concrete::default_buff(None, name, 5000)));
            assert_eq!(cast(&mut fx, id, pc, mob, 1).0, 0);
            assert!(!additions::has(&fx.t.w, mob, name), "{id}");
            assert!(fx.rng_args().is_empty());
        }
    }
}
