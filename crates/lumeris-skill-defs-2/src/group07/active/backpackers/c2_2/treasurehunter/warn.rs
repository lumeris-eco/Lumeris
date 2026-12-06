//! Treasure Hunter skill 2428: Warn, a defence buff on the caster or its possession host.
//! Registered ids: 2428.
//!
//! Also the small buff-handler helpers the neighbouring skill files share.

use lumeris_db::buff::BuffFlag;
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Level of the addition's skill inside a handler; an addition without a skill reads 0.
pub(crate) fn level(c: &AdditionCore) -> u8 {
    c.skill.as_ref().map_or(0, |s| s.level)
}

/// Broadcasts BUFF_CHANGE of `a` to every actor that can see it, `a` included.
pub(crate) fn buff_change(w: &mut World, a: ActorKey) {
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Sets buff flag `f` to `on`, then broadcasts BUFF_CHANGE of `a` to its viewers (to `a` too when `to_self`).
pub(crate) fn flag_bc(w: &mut World, a: ActorKey, f: BuffFlag, on: bool, to_self: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(f, on);
    }
    broadcast(w, EventType::BuffChange, None, a, to_self);
}

/// Adds `v`, cast to i16, to an i16 status field with wrapping arithmetic.
pub(crate) fn add16(w: &mut World, a: ActorKey, f: fn(&mut Status) -> &mut i16, v: i32) {
    if let Ok(x) = w.actor_mut(a) {
        let p = f(&mut x.status);
        *p = p.wrapping_add(cast_i16(v));
    }
}

/// A default buff with the given start/end handlers.
pub(crate) fn buff(arg: &SkillArg, name: &str, lifetime: i32, start: additions::BehFn, end: additions::BehFn) -> additions::Buff {
    default_buff(arg.skill.clone(), name, lifetime, lifetime, FnBehavior { start: Some(start), end: Some(end), ..Default::default() })
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears `arg.d_actor`; puts the default buff "Warn" on the possession host (else the caster) for
/// `[0, 40, 60, 80, 100, 120][lv] * 1000` ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the duration table ends the skill here
    let Some(&t) = [0, 40, 60, 80, 100, 120].get(usize::from(lv)) else { return };
    let lifetime = 1000 * t;
    arg.d_actor = 0;
    // a non-PC caster (a partner's act cube, a mob's skill list) does nothing
    if w.pc(s).is_err() {
        return;
    }
    let real = get_possessed_actor(w, s);
    additions::apply(w, real, buff(arg, "Warn", lifetime, start, end));
}

/// `def_skill += 7 + level` (kept under `ST_LEFT_DEF`), sets the Warning flag, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 7 + i32::from(level(c));
    c.set_var("ST_LEFT_DEF", v);
    add16(w, a, |s| &mut s.def_skill, v);
    flag_bc(w, a, BuffFlag::Warning, true, true);
}

/// Takes the stored defence back off, clears the Warning flag, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add16(w, a, |s| &mut s.def_skill, -c.var("ST_LEFT_DEF"));
    flag_bc(w, a, BuffFlag::Warning, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;

    /// lv 2 on the PC itself: Warn 60 s, def +9, flag on; reverted at the end; `d_actor` cleared.
    #[tokio::test(start_paused = true)]
    async fn warn_lv2_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let def0 = fx.t.w.actor(pc).map(|a| a.status.def_skill).unwrap_or_default();
        let arg = run(&mut fx, 2428, 2, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Warn".into(), target: pc, life: 60000 }]);
        assert_eq!(arg.d_actor, 0);
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.def_skill - def0, a.buff.test(BuffFlag::Warning)), (9, true));
        fx.t.advance(60_001).await;
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.def_skill, a.buff.test(BuffFlag::Warning)), (def0, false));
        fx.check_clean("2428 lv2");
    }

    /// A partner caster: nothing is applied.
    #[test]
    fn warn_non_pc_caster_does_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let p = fx.partner;
        run(&mut fx, 2428, 1, p, p);
        assert!(fx.trace().is_empty());
    }
}
