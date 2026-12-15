//! The concrete additions, one file each: builder `fn`s such as `stun(w, skill, target, lifetime) -> Buff` that
//! run the side effects of creating the addition. The caller then hands the `Buff` to `additions::apply`.

mod analysis;
mod berserk;
mod blood_leech;
mod cannot_move;
mod cast_speed_boost;
mod confuse;
mod default_buff;
mod default_passive_skill;
mod exp_up;
mod field_regen;
mod fish;
mod freeze;
mod hot_spring;
mod hp_recovery;
mod invisible;
mod knowledge;
mod medicine1;
mod medicine2;
mod medicine3;
mod move_speed_down;
mod mp_recovery;
mod mushroom;
mod other_addition;
mod partner_injury_debuff;
mod poison;
mod seals;
mod silence;
mod skill_cd;
mod sleep;
mod slow_foot;
mod some_type_avo_up;
mod some_type_dam_up;
mod some_type_hit_up;
mod sp_leech;
mod sp_recovery;
mod speed_boost;
mod stat_boost;
mod stiff;
mod stone;
mod stun;
mod zombie;

pub use analysis::*;
pub use berserk::*;
pub use blood_leech::*;
pub use cannot_move::*;
pub use cast_speed_boost::*;
pub use confuse::*;
pub use default_buff::*;
pub use default_passive_skill::*;
pub use exp_up::*;
pub use field_regen::*;
pub use fish::*;
pub use freeze::*;
pub use hot_spring::*;
pub use hp_recovery::*;
pub use invisible::*;
pub use knowledge::*;
pub use medicine1::*;
pub use medicine2::*;
pub use medicine3::*;
pub use move_speed_down::*;
pub use mp_recovery::*;
pub use mushroom::*;
pub use other_addition::*;
pub use partner_injury_debuff::*;
pub use poison::*;
pub use seals::*;
pub use silence::*;
pub use skill_cd::*;
pub use sleep::*;
pub use slow_foot::*;
pub use some_type_avo_up::*;
pub use some_type_dam_up::*;
pub use some_type_hit_up::*;
pub use sp_leech::*;
pub use sp_recovery::*;
pub use speed_boost::*;
pub use stat_boost::*;
pub use stiff::*;
pub use stone::*;
pub use stun::*;
pub use zombie::*;

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AbnormalStatus;
use lumeris_db::global::ActorType;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::{AdditionCore, BaseKind, Buff, Class};
use crate::combat::numcast;
use crate::events::EventType;
use crate::world::World;
use crate::world::broadcast::broadcast;

/// `as_any`/`as_any_mut` of a behaviour struct.
macro_rules! any_impl {
    () => {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    };
}
pub(crate) use any_impl;

/// A `DefaultBuff`-family object of `class` with no subscriber yet.
pub(crate) fn new_buff(
    name: impl Into<String>,
    skill: Option<Skill>,
    lifetime: i32,
    period: i32,
    class: Class,
) -> Buff {
    Buff::new(AdditionCore::new(name, BaseKind::Buff, skill, lifetime, period), class)
}

/// Debuff lifetime after resist: `lifetime * (1 - abnormal[k] / 100)`, truncated to i32.
// intentional: `abn / 100` is integer division, so resist 1-99 does nothing, 100-199 gives 0 and 200+ a negative
// lifetime.
pub(crate) fn resisted(w: &World, a: ActorKey, k: AbnormalStatus, lifetime: i32) -> i32 {
    let abn = w.resolve(a).map_or(0, |x| x.actor.abnormal[k]);
    numcast::cast_i32_f32(lifetime as f32 * (1f32 - f32::from(abn / 100)))
}

/// The low 32 bits of an i64.
pub(crate) fn low32(v: i64) -> u32 {
    numcast::cast_u32_u64(v.cast_unsigned())
}

/// Only an `ActorType::Mob` whose mob type contains "boss" (`is_boss_mob`).
pub fn is_boss(w: &World, a: ActorKey) -> bool {
    w.resolve(a).is_some_and(|x| {
        x.actor.actor_type() == ActorType::Mob
            && x.actor
                .as_mob()
                .and_then(|m| m.base_data.as_ref())
                .is_some_and(|d| crate::combat::skill::is_boss_mob(d.mob_type.name()))
    })
}

/// The boss check of the debuff builders: a boss without `immune` gets `default_buff(immune, life)` applied now,
/// before the debuff itself; a boss that has it gets the debuff disabled. Returns whether the debuff is enabled.
pub(crate) fn boss_immunity(w: &mut World, skill: &Option<Skill>, a: ActorKey, immune: &str, life: i32) -> bool {
    if !is_boss(w, a) {
        return true;
    }
    if super::has(w, a, immune) {
        return false;
    }
    super::apply(w, a, default_buff(skill.clone(), immune, life));
    true
}

/// Broadcasts BUFF_CHANGE about `a` to every actor that can see it (`a` itself too when `to_src`).
pub fn bc_to(w: &mut World, a: ActorKey, to_src: bool) {
    broadcast(w, EventType::BuffChange, None, a, to_src);
}

pub fn bc(w: &mut World, a: ActorKey) {
    bc_to(w, a, true);
}

/// Sets or clears buff flag `f` on `a`.
pub fn set_flag(w: &mut World, a: ActorKey, f: BuffFlag, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(f, on);
    }
}

pub fn test_flag(w: &World, a: ActorKey, f: BuffFlag) -> bool {
    w.resolve(a).is_some_and(|x| x.actor.buff.test(f))
}

/// `hp > 0` and no `BuffFlag::Dead`.
pub(crate) fn alive(w: &World, a: ActorKey) -> bool {
    w.resolve(a).is_some_and(|x| x.actor.hp > 0 && !x.actor.buff.test(BuffFlag::Dead))
}

/// `broadcast(hpmpsp-update, actor, true)` incl. the actor's own mob handler (boss MobRecover).
pub(crate) fn hpu(w: &mut World, a: ActorKey) {
    crate::combat::skill::hpmpsp(w, a);
}

/// Runs the actor's own HPMPSP update handler only (PC view or mob), with no viewer broadcast.
pub(crate) fn hpmpsp_self(w: &mut World, a: ActorKey) {
    let Some(x) = w.resolve(a) else { return };
    if x.actor.as_pc().is_some() {
        if let Some(sid) = w.session_of(a) {
            crate::pc::view::on_hpmpsp_update(w, sid, a, None);
        }
    } else if x.actor.actor_type() == ActorType::Mob {
        crate::combat::mob::on_hpmpsp_update(w, a);
    }
}

pub(crate) use super::end_self;

/// Removes the addition under its own name from inside its own update (fish, zombie): the entry goes; the end runs
/// inline (`end_self`) when this addition is activated.
pub(crate) fn remove_self(
    w: &mut World,
    a: ActorKey,
    c: &mut AdditionCore,
    end: fn(&mut World, ActorKey, &mut AdditionCore),
) {
    if !super::has(w, a, &c.name) {
        return;
    }
    if c.activated {
        end_self(w, a, c, end);
    } else {
        super::remove_only(w, a, &c.name);
    }
}

/// Start/end of the plain flag debuffs (sleep, confuse, silence, stun, stiff, cannot-move, exp-up): set or clear
/// the flag, BUFF_CHANGE, and on start `cancel_skill_cast` when `cancel_cast`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FlagBeh {
    pub flag: BuffFlag,
    pub cancel_cast: bool,
}

impl super::Behavior for FlagBeh {
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, self.flag, true);
        bc(w, a);
        if self.cancel_cast {
            crate::combat::skill::cancel_skill_cast(w, a);
        }
    }
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, self.flag, false);
        bc(w, a);
    }
    any_impl!();
}

/// The resisted, boss-blocked flag debuffs (Sleep, Confuse, Silence, Stun): a default buff of `name`
/// with the resisted lifetime.
pub(crate) fn flag_debuff(
    w: &mut World,
    skill: Option<Skill>,
    a: ActorKey,
    lifetime: i32,
    (name, class, k, immune, flag): (&str, Class, AbnormalStatus, &str, BuffFlag),
) -> Buff {
    let l = resisted(w, a, k, lifetime);
    let enabled = boss_immunity(w, &skill, a, immune, 30000);
    let mut b = new_buff(name, skill, l, l, class);
    b.core.enabled = enabled;
    b.beh.push(Box::new(FlagBeh { flag, cancel_cast: true }));
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{FIXTURE_MAP, TestWorld};

    /// Resist: abnormal 99 → full, 100 → 0, 250 → negative.
    #[test]
    fn resist() {
        let mut t = TestWorld::new();
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10, 10);
        for (abn, want) in [(0, 10000), (99, 10000), (100, 0), (199, 0), (250, -10000)] {
            t.w.actor_mut(pc).unwrap().abnormal[AbnormalStatus::Sleep] = abn;
            assert_eq!(resisted(&t.w, pc, AbnormalStatus::Sleep, 10000), want, "abn {abn}");
        }
    }
}
