//! PassiveStr: passive +20 STR.
//! Registered ids: 25000.
//!
//! Also the shared passive helpers of the `sunflower` skills and the test helpers of `cof`, `extra` and `sunflower`.

use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_skill::kit::var_stat::Field;
use lumeris_skill::prelude::*;

/// A `default_passive_skill(arg.skill, name, true)` with `start`/`end` attached, applied to `a`.
pub(crate) fn apply_passive(w: &mut World, a: ActorKey, arg: &SkillArg, name: &str, start: BehFn, end: BehFn) {
    let mut b = default_passive_skill(arg.skill.clone(), name, true);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, a, b);
}

/// `status.f += v`, wrapping on i16 overflow.
pub(crate) fn add(w: &mut World, a: ActorKey, f: Field, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        let s = f(&mut x.status);
        *s = s.wrapping_add(v);
    }
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the passive "PassiveStr" on d. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, d, arg, "PassiveStr", start, end);
}

/// +20 STR.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.str_skill, 20);
}

/// -20 STR.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.str_skill, -20);
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use lumeris_db::actor::Actor;
    use lumeris_db::skill::{Skill, SkillData};
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_map_core::world::HandlerKind;
    use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
    use lumeris_skill::testkit::SkillFixture;

    use super::*;

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        crate::ROWS.iter().flat_map(|r| r.iter()).find(|e| e.id == id).expect("registered")
    }

    pub(crate) fn skill(id: u32, lv: u8) -> Option<Skill> {
        Some(Skill { data: Arc::new(SkillData { id, ..Default::default() }), level: lv, ..Default::default() })
    }

    /// A cast arg as `skill_cast` hands it to `proc` (`arg_type = Active`) with a level-`lv` skill `id` (the
    /// fixture data has no skills).
    pub(crate) fn arg(fx: &SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        SkillArg { skill: skill(id, lv), arg_type: lumeris_map_core::events::SkillArgType::Active, ..fx.arg(id, lv, s, d) }
    }

    /// `proc` of row `id` in one step; returns the arg.
    pub(crate) fn run(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        let mut a = arg(fx, id, lv, s, d);
        let e = entry(id);
        fx.t.step(|w| (e.proc)(w, s, d, &mut a, lv));
        a
    }

    /// `before_cast` of mob row `id` in one step; returns the arg.
    pub(crate) fn before(fx: &mut SkillFixture, id: u32, s: ActorKey, d: Option<ActorKey>, lv: u8) -> SkillArg {
        let mut a = arg(fx, id, lv, s, d.unwrap_or(s));
        let b = entry(id).before_cast.expect("mob row");
        fx.t.step(|w| b(w, s, d, &mut a, lv));
        a
    }

    /// `try_cast` of row `id` in one step.
    pub(crate) fn try_(fx: &mut SkillFixture, id: u32, s: ActorKey, d: Option<ActorKey>) -> i32 {
        let mut a = arg(fx, id, 1, s, d.unwrap_or(s));
        let e = entry(id);
        fx.t.step(|w| (e.try_cast)(w, s, d, &mut a))
    }

    /// The trace without the area lookups and the magic attack's own removal of "Relement".
    pub(crate) fn tr(fx: &mut SkillFixture) -> Vec<Tr> {
        fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. }) && !matches!(t, Tr::Remove { name } if name == "Relement")).collect()
    }

    /// A visible mob (HP 1000) at `(x, y)` on the fixture map.
    pub(crate) fn mob_at(fx: &mut SkillFixture, x: i16, y: i16) -> ActorKey {
        let mut a = Actor::Mob(Box::default());
        (a.map_id, a.x, a.y, a.hp, a.max_hp) = (FIXTURE_MAP, x, y, 1000, 1000);
        let w = &mut fx.t.w;
        let k = insert_actor(w, a, HandlerKind::Mob);
        register_actor(w, k, FIXTURE_MAP);
        let k = current_key(w, k).unwrap_or(k);
        if let Ok(a) = w.actor_mut(k) {
            a.invisible = false;
        }
        k
    }

    /// One passive stat row: applied on d, `field` +20, removing it restores the field; no draw.
    pub(crate) fn passive_case(id: u32, name: &str, field: fn(&lumeris_db::status::Status) -> i16) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(try_(&mut fx, id, pc, Some(pc)), 0);
        let before = fx.t.w.actor(pc).map(|a| field(&a.status)).expect("pc");
        run(&mut fx, id, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 0 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| field(&a.status)), Ok(before.wrapping_add(20)));
        additions::remove(&mut fx.t.w, pc, name);
        assert_eq!(fx.t.w.actor(pc).map(|a| field(&a.status)), Ok(before));
        assert!(fx.rng_args().is_empty());
        fx.check_clean(name);
    }

    #[test]
    fn passive_str_trace() {
        passive_case(25000, "PassiveStr", |s| s.str_skill);
    }
}
