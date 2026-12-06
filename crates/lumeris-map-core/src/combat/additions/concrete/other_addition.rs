//! Builders of the generic "other" addition (`BaseKind::Other`), which has no handlers of its own.

use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use crate::combat::additions::{AdditionCore, BaseKind, Buff, Class};
use crate::events::SkillArg;

/// The full form: source actor, name, lifetime, period, damage, skill arg and `donotsendinfo`; every other builder
/// here forwards to it.
#[allow(clippy::too_many_arguments)] // one argument per addition field
pub fn other_addition_full(
    skill: Option<Skill>,
    s_actor: Option<ActorKey>,
    name: impl Into<String>,
    lifetime: i32,
    period: i32,
    damage: i32,
    arg: Option<SkillArg>,
    donotsendinfo: bool,
) -> Buff {
    let mut core = AdditionCore::new(name, BaseKind::Other, skill, lifetime, period);
    core.s_actor = s_actor;
    core.damage = damage;
    core.arg = arg;
    core.donotsendinfo = donotsendinfo;
    Buff::new(core, Class::Other)
}

/// Period = lifetime, no source, `donotsendinfo = false`.
pub fn other_addition(skill: Option<Skill>, name: impl Into<String>, lifetime: i32) -> Buff {
    other_addition_full(skill, None, name, lifetime, lifetime, 0, None, false)
}

/// Period = lifetime, no source, with `donotsendinfo`.
pub fn other_addition_info(skill: Option<Skill>, name: impl Into<String>, lifetime: i32, donotsendinfo: bool) -> Buff {
    other_addition_full(skill, None, name, lifetime, lifetime, 0, None, donotsendinfo)
}

/// Its own period, no source.
pub fn other_addition_period(skill: Option<Skill>, name: impl Into<String>, lifetime: i32, period: i32) -> Buff {
    other_addition_full(skill, None, name, lifetime, period, 0, None, false)
}

/// With a source actor, its own period and damage.
pub fn other_addition_src(
    skill: Option<Skill>,
    s_actor: ActorKey,
    name: impl Into<String>,
    lifetime: i32,
    period: i32,
    damage: i32,
) -> Buff {
    other_addition_full(skill, Some(s_actor), name, lifetime, period, damage, None, false)
}
