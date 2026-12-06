//! Shared helpers for the H.E.ART skills (10101-10109). Not registered as a skill itself.
//!
//! The common cast and proc live in `lumeris_skill::kit::heart`; this file holds the fire-side glue the skills share.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, BehFn, FnBehavior};
use lumeris_map_core::pc::info::send_actor_hpmpsp;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

/// The actors in `area(caster, r, true)` that are PCs, in area order.
pub(crate) fn pcs_around(w: &World, caster: ActorKey, r: i16) -> Vec<ActorKey> {
    area::area(w, caster, r, true).into_iter().filter(|&a| w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Pc)).collect()
}

/// Sends max and current HP/MP/SP to that PC's own client, when it has one.
pub(crate) fn send_own_hpmpsp(w: &mut World, p: ActorKey) {
    if let Some(sid) = w.session_of(p) {
        send_actor_hpmpsp(w, sid, p);
    }
}

/// Applies a 10000 ms default buff `name` to `t`; the start and end handlers read the amount `v` from the buff's
/// `"v"` variable.
pub(crate) fn buff(w: &mut World, t: ActorKey, arg: &SkillArg, name: &str, v: i32, start: BehFn, end: BehFn) {
    let mut b = default_buff(arg.skill.clone(), name, 10000, 10000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    b.core.set_var("v", v);
    additions::apply(w, t, b);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_map_core::timed::managers::{EngagePoint, engage_point_set};
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{run, try_};

    pub(crate) fn ep(fx: &SkillFixture) -> i32 {
        fx.t.w.pc(fx.pc).map_or(-1, EngagePoint::current)
    }

    /// The caster opens a session with `ep` points, a second PC joins with one orb; returns that PC.
    pub(crate) fn one_orb(fx: &mut SkillFixture, id: u32, ep: i32) -> ActorKey {
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            engage_point_set(p, ep);
        }
        assert_eq!(try_(fx, id, pc, Some(pc), 1), 0);
        let (_, helper) = fx.t.add_pc(lumeris_map_core::testkit::FIXTURE_MAP, 10050, 10250);
        if let Ok(a) = fx.t.w.actor_mut(helper) {
            a.invisible = false;
            a.hp = 1000;
            a.max_hp = 1000;
        }
        assert_eq!(fx.t.w.heart_accept(pc, helper, lumeris_map_core::quest::quest::now()), 1);
        helper
    }

    /// `try_cast` without enough EP → -14; without a supporter the proc does nothing and keeps the EP.
    pub(crate) fn heart_fail_paths(id: u32, cost: i32) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            engage_point_set(p, cost - 1);
        }
        assert_eq!(try_(&mut fx, id, pc, Some(pc), 1), -14);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            engage_point_set(p, cost);
        }
        assert_eq!(try_(&mut fx, id, pc, Some(pc), 1), 0);
        fx.trace();
        run(&mut fx, id, pc, pc, 1);
        assert!(fx.trace().is_empty());
        assert_eq!(ep(&fx), cost);
        assert!(fx.rng_args().is_empty());
    }
}
