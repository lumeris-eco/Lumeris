//! Eraser skill Demacia: an area physical hit behind a recast lock.
//! Registered ids: 2508.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;

const LIFETIME: [i32; 6] = [0, 10000, 15000, 15000, 15000, 20000];

/// -30 while the caster has `"Demacia"`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Demacia") { -30 } else { 0 }
}

/// The caster's `"Demacia"` recast lock (no handlers).
fn lock(w: &mut World, s: ActorKey, arg: &SkillArg, life: i32) {
    additions::apply(w, s, default_buff(arg.skill.clone(), "Demacia", life, life, FnBehavior::default()));
}

/// Applies the lock; for every actor of a 150-unit area around `d`: a valid attack target joins the list, then (valid
/// or not) a `Confuse` addition roll at 10 % restarts the caster's lock on success; then one `physical_attack_2` on
/// the list, k `1.3+0.7·lv`. RNG: one `rnd(0, 99)` per area actor → [`physical_attack_2` draws].
// The lock only ever sits on the caster: a success restarts the caster's own lock and puts nothing on the actor that
// was rolled, neither a lock nor a stiff, so allies never carry a permanent "Demacia".
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level outside the table does nothing
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    lock(w, s, arg, life);
    let factor = 1.3f32 + 0.7f32 * f32::from(lv);
    let mut affected = Vec::new();
    for i in area::area(w, d, 150, true) {
        if check_valid_attack_target(w, s, i) {
            affected.push(i);
        }
        // one draw per area actor
        if can_addition_apply_default(w, s, i, DefaultAdditions::Confuse, 10) {
            // the caster's own entry re-applies the lock; any other actor only restarts the caster's lock
            if i == s { lock(w, s, arg, life) } else { additions::restart(w, s, "Demacia") }
        }
    }
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &affected, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, cast, run};

    #[test]
    fn demacia_try_cast_locked_while_active() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run_lock(&mut fx, pc);
        assert_eq!(cast(&mut fx, 2508, 1, pc, mob), -30);
    }

    fn run_lock(fx: &mut SkillFixture, pc: ActorKey) {
        let arg = fx.arg(2508, 1, pc, pc);
        fx.t.step(|w| lock(w, pc, &arg, 10000));
        fx.trace();
    }

    /// lv 1 around the mob (mob, PC and partner in 150; one addition roll each): a success (9 < 10) restarts the
    /// caster's lock; nothing is applied to the others.
    #[test]
    fn demacia_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([9, 50, 50].into_iter().chain(PHYS));
        run(&mut fx, 2508, 1, pc, mob);
        let tr = fx.trace();
        let lock = Tr::Apply { name: "Demacia".into(), target: pc, life: 10000 };
        assert_eq!(tr[0], lock);
        assert_eq!(tr.iter().filter(|t| **t == lock).count(), 2);
        assert!(!tr.iter().any(|t| matches!(t, Tr::Apply { target, .. } if *target == mob)), "no foreign lock");
        assert!(tr.iter().any(|t| matches!(t, Tr::Phys { n: 1, .. })));
        fx.rng_args();
    }

    /// A success on another actor only restarts the caster's lock (its start runs again): no second apply, the lock
    /// stays on the caster alone.
    #[test]
    fn demacia_other_actor_restarts_lock_only() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([50, 9, 50].into_iter().chain(PHYS));
        run(&mut fx, 2508, 1, pc, mob);
        let tr = fx.trace();
        let lock = Tr::Apply { name: "Demacia".into(), target: pc, life: 10000 };
        assert_eq!(tr.iter().filter(|t| **t == lock).count(), 1);
        assert!(fx.t.w.resolve(pc).is_some_and(|a| a.actor.status.additions.get("Demacia").is_some()));
        assert!(fx.t.w.resolve(mob).is_some_and(|a| a.actor.status.additions.get("Demacia").is_none()));
        fx.rng_args();
    }
}
