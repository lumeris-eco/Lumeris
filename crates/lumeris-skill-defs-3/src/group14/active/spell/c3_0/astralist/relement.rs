//! Relement: an element-weapon imbue that the magic damage code converts and consumes.
//! Registered ids: 3378.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{bc, buff, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Points the arg's target at the caster, then applies "Relement" to `d` for 150000 + 30000 * lv ms (the magic
/// damage code converts the element and removes it). No random draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.d_actor = w.resolve(s).map_or(0, |a| a.actor.actor_id.0);
    let beh = FnBehavior {
        start: Some(start),
        end: Some(end),
        ..Default::default()
    };
    additions::apply(
        w,
        d,
        buff(arg, "Relement", 150000 + 30000 * i32::from(lv), beh),
    );
}

/// Sets ElementWeaponImbue3RD.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::ElementWeaponImbue3RD, true);
    bc(w, a, true);
}

/// Clears ElementWeaponImbue3RD.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::ElementWeaponImbue3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 1 on the mob: the arg now names the caster; 180 s ElementWeaponImbue3RD on the mob. No draw.
    #[test]
    fn relement_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let a = run(&mut fx, 3378, 1, pc, mob);
        assert_eq!(
            a.d_actor,
            fx.t.w.resolve(pc).map_or(0, |a| a.actor.actor_id.0)
        );
        assert_eq!(fx.trace(), [apply("Relement", mob, 180_000)]);
        assert!(buff_on(&fx, mob, BuffFlag::ElementWeaponImbue3RD));
        assert!(fx.rng_args().is_empty());
    }
}
