//! Guard Up (Fencer passive): raises defense by a share of the item defense plus a flat amount.
//! Registered ids: 106.
//!
//! Also holds the default passive helpers (`apply_passive`, `marker`, `level`, `hand`, `pet_of`, `Attached`) used
//! by every `group16` passive.

use std::any::Any;

use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, Behavior, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::{check_mob_type, get_pet};
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

/// Builds `default_passive_skill(arg.skill, name, active)` with the given start/end handlers, then applies it on
/// `target`.
pub(crate) fn apply_passive(w: &mut World, target: ActorKey, arg: &SkillArg, name: &str, active: bool, start: BehFn, end: BehFn) {
    let mut b = default_passive_skill(arg.skill.clone(), name, active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, target, b);
}

/// A passive with empty start/end handlers: only the addition entry (and the base status recalculation) exists.
pub(crate) fn marker(w: &mut World, target: ActorKey, arg: &SkillArg, name: &str, active: bool) {
    additions::apply(w, target, default_passive_skill(arg.skill.clone(), name, active));
}

/// The skill level of a handler (0 without a skill).
pub(crate) fn level(c: &AdditionCore) -> u8 {
    c.skill.as_ref().map_or(0, |s| s.level)
}

/// The caster's pet (`get_pet`) and whether its mob type is `ty`; `None` without a pet.
pub(crate) fn pet_of(w: &World, s: ActorKey, ty: &str) -> Option<(ActorKey, bool)> {
    let pet = get_pet(w, s)?;
    Some((pet, w.resolve(pet).is_some_and(|m| check_mob_type(&m.actor, ty))))
}

/// Handlers of a passive whose attached actor is not the actor holding it (lion power: the pet; element damage up:
/// the caster): they run on `actor`.
pub(crate) struct Attached {
    pub actor: ActorKey,
    pub start: BehFn,
    pub end: BehFn,
}

impl Behavior for Attached {
    fn start(&mut self, w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
        (self.start)(w, self.actor, c);
    }
    fn end(&mut self, w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
        (self.end)(w, self.actor, c);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

const ARM: [i32; 6] = [0, 2, 5, 7, 9, 12];
const NUM: [i32; 6] = [0, 2, 4, 6, 8, 10];
const FIELDS: [(&str, Field); 2] = [("GuardUp_arm", |s| &mut s.def_add_skill), ("GuardUp_num", |s| &mut s.def_add_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "GuardUp" on the caster. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "GuardUp", true, start, end);
}

/// `def_add_skill += (def_add_item * (ARM[lv] / 100.0)) as i32` (f32), then `+= NUM[lv]`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(level(c));
    // a level past the table ends the handler here and adds nothing
    let (Some(&pct), Some(&num)) = (ARM.get(lv), NUM.get(lv)) else { return };
    let Ok(item) = w.actor(a).map(|x| x.status.def_add_item) else { return };
    let arm = cast_i32_f32(f32::from(item) * (pct as f32 / 100.0f32));
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, arm), (FIELDS[1].0, FIELDS[1].1, num)]);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use lumeris_db::mob::MobType;
    use lumeris_db::skill::{Skill, SkillData};
    use lumeris_db::status::Status;
    use lumeris_map_core::combat::additions::concrete::SomeTypeBeh;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::reg::ROWS;

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    pub(crate) fn skill(id: u32, lv: u8) -> Option<Skill> {
        Some(Skill { data: Arc::new(SkillData { id, ..Default::default() }), level: lv, ..Default::default() })
    }

    /// `proc` of row `id` with a level-`lv` skill in the arg (the fixture data has no skills), in one step.
    pub(crate) fn run(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) {
        let mut arg = fx.arg(id, lv, s, d);
        arg.skill = skill(id, lv);
        let e = entry(id);
        fx.t.step(|w| (e.proc)(w, s, d, &mut arg, lv));
    }

    /// `try_cast` of row `id` by the fixture PC.
    pub(crate) fn try_(fx: &mut SkillFixture, id: u32, lv: u8) -> i32 {
        let pc = fx.pc;
        let mut arg = fx.arg(id, lv, pc, pc);
        arg.skill = skill(id, lv);
        let e = entry(id);
        fx.t.step(|w| (e.try_cast)(w, pc, Some(pc), &mut arg))
    }

    pub(crate) fn st(fx: &SkillFixture, k: ActorKey) -> Status {
        fx.t.w.actor(k).map(|a| (*a.status).clone()).expect("actor")
    }

    pub(crate) fn activated(fx: &SkillFixture, k: ActorKey, name: &str) -> Option<bool> {
        additions::get(&fx.t.w, k, name).map(|b| b.core.activated)
    }

    /// PC passive at `lv`: one Apply of `name` on the PC, no draw, stored with `active`.
    pub(crate) fn traced(fx: &mut SkillFixture, id: u32, lv: u8, name: &str, active: bool) {
        fx.script([]);
        let pc = fx.pc;
        run(fx, id, pc, pc, lv);
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(activated(fx, pc, name), Some(active));
        fx.check_clean(name);
    }

    /// A marker passive: stored active on the PC, no stat change.
    pub(crate) fn check_marker(id: u32, name: &str) {
        let mut fx = SkillFixture::new();
        let before = st(&fx, fx.pc).def_add_skill;
        traced(&mut fx, id, 1, name, true);
        assert_eq!(st(&fx, fx.pc).def_add_skill, before);
    }

    /// The handlers of a passive with the gate open, at `lv`, on the PC.
    pub(crate) fn forced(fx: &mut SkillFixture, id: u32, lv: u8, name: &str, start: BehFn, end: BehFn) {
        fx.script([]);
        let pc = fx.pc;
        let arg = SkillArg { skill: skill(id, lv), ..SkillArg::default() };
        fx.t.step(|w| apply_passive(w, pc, &arg, name, true, start, end));
        assert!(fx.rng_args().is_empty());
    }

    /// `forced`, then the `*_skill` fields read by `f` equal `want`; removing the passive restores them.
    pub(crate) fn round_trip<const N: usize>(
        id: u32,
        lv: u8,
        name: &str,
        (start, end): (BehFn, BehFn),
        f: fn(&Status) -> [i16; N],
        want: [i16; N],
    ) {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let before = f(&st(&fx, pc));
        forced(&mut fx, id, lv, name, start, end);
        let got = f(&st(&fx, pc));
        let delta: Vec<i16> = got.iter().zip(before).map(|(g, b)| g.wrapping_sub(b)).collect();
        assert_eq!(delta, want, "{name} lv {lv}");
        additions::remove(&mut fx.t.w, pc, name);
        assert_eq!(f(&st(&fx, pc)), before, "{name} lv {lv} end");
        fx.check_clean(name);
    }

    /// A pet of `mob_type` for the fixture PC, max HP `max_hp`.
    pub(crate) fn add_pet(fx: &mut SkillFixture, mob_type: MobType, max_hp: u32) -> ActorKey {
        use lumeris_db::actor::{Actor, ActorMob, ActorPet};
        use lumeris_db::mob::data::MobData;
        use lumeris_map_core::testkit::FIXTURE_MAP;
        use lumeris_map_core::world::HandlerKind;
        use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};

        let data = MobData { mob_type, ..MobData::default() };
        let pet = ActorPet { base: ActorMob { base_data: Some(Arc::new(data)), ..ActorMob::default() }, ..ActorPet::default() };
        let mut a = Actor::Pet(Box::new(pet));
        (a.map_id, a.hp, a.max_hp) = (FIXTURE_MAP, max_hp, max_hp);
        let w = &mut fx.t.w;
        let k = insert_actor(w, a, HandlerKind::Mob);
        register_actor(w, k, FIXTURE_MAP);
        let k = current_key(w, k).unwrap_or(k);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.pet = Some(k);
        }
        k
    }

    /// A some-type passive at lv 4: one Apply on the PC, every type at 12, in table order.
    pub(crate) fn check_some_type(id: u32, name: &str, types: &[MobType]) {
        let mut fx = SkillFixture::new();
        traced(&mut fx, id, 4, name, true);
        let got = additions::get(&fx.t.w, fx.pc, name).and_then(|b| b.behavior::<SomeTypeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(got, Some(types.iter().map(|&t| (t, 12)).collect()));
    }

    #[test]
    fn guard_up_lv3_trace() {
        traced(&mut SkillFixture::new(), 106, 3, "GuardUp", true);
    }

    /// Expected values: def_add_item 50/100/150/200 → lv1 1/2/3/4, lv3 3/7/10/14, lv5 6/12/18/24 (+ NUM[lv]).
    #[test]
    fn guard_up_values() {
        for (lv, item, arm) in [(1u8, 50i16, 1i16), (1, 200, 4), (3, 100, 7), (3, 150, 10), (5, 50, 6), (5, 200, 24)] {
            let mut fx = SkillFixture::new();
            let pc = fx.pc;
            if let Ok(a) = fx.t.w.actor_mut(pc) {
                a.status.def_add_item = item;
            }
            let before = st(&fx, pc).def_add_skill;
            forced(&mut fx, 106, lv, "GuardUp", start, end);
            let num = [0i16, 2, 4, 6, 8, 10][usize::from(lv)];
            assert_eq!(st(&fx, pc).def_add_skill - before, arm + num, "lv {lv} item {item}");
            additions::remove(&mut fx.t.w, pc, "GuardUp");
            assert_eq!(st(&fx, pc).def_add_skill, before);
        }
    }
}
