//! Ice Def: the Lord Knight raises its own defence with every cast.
//! Registered ids: 20013.

use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_map_core::combat::numcast::cast_i16_f32;
use lumeris_skill::prelude::*;

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// `def_add_skill += def * 0.35` (as i16), then a "FrozenResilience" `default_buff` of 9000000 ms on the caster
/// without handlers. RNG: none.
// intentional: the def add lives outside the buff, so it stacks per cast and is never reverted
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if let Ok(a) = w.actor_mut(s) {
        let defadd = cast_i16_f32(f32::from(a.status.def) * 0.35);
        // security: the endless stack saturates instead of wrapping the boss def negative
        a.status.def_add_skill = a.status.def_add_skill.saturating_add(defadd);
    }
    additions::apply(w, s, default_buff(arg.skill.clone(), "FrozenResilience", 9_000_000));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr};

    /// def 100 → +35 per cast; a second cast stacks to +70 and the buff's end does not revert it.
    #[test]
    fn ice_def_edge_stacks_per_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.def = 100;
        }
        run(&mut fx, 20013, mob, mob, 1);
        assert_eq!(tr(&mut fx), [Tr::Apply { name: "FrozenResilience".into(), target: mob, life: 9_000_000 }]);
        run(&mut fx, 20013, mob, mob, 1);
        additions::remove(&mut fx.t.w, mob, "FrozenResilience");
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.def_add_skill), Ok(70));
        assert!(fx.rng_args().is_empty());
    }

    /// def 200 → `def_add_skill += 70` per cast (two casts → 140), "FrozenResilience" replaced each time.
    #[test]
    fn ice_def_stacks_per_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.def = 200;
        }
        run(&mut fx, 20013, mob, mob, 1);
        run(&mut fx, 20013, mob, mob, 1);
        let apply = Tr::Apply { name: "FrozenResilience".into(), target: mob, life: 9_000_000 };
        assert_eq!(tr(&mut fx).into_iter().filter(|t| *t == apply).count(), 2);
        assert!(additions::has(&fx.t.w, mob, "FrozenResilience"));
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.def_add_skill), Ok(140));
    }

    /// security: the endless stack saturates at `i16::MAX` instead of wrapping negative.
    #[test]
    fn ice_def_stack_saturates() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.status.def, a.status.def_add_skill) = (200, i16::MAX - 10);
        }
        run(&mut fx, 20013, mob, mob, 1);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.def_add_skill), Ok(i16::MAX));
    }
}
