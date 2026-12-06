//! Passive skill additions: no lifetime and no timer.

use lumeris_db::skill::Skill;

use crate::combat::additions::{AdditionCore, BaseKind, Buff, Class};

/// A passive addition: lifetime 0, no timer; `if_activate` decides whether its start runs.
pub fn default_passive_skill(skill: Option<Skill>, name: impl Into<String>, if_activate: bool) -> Buff {
    passive(skill, name, if_activate, Class::Passive)
}

/// The passive base of `class` (plain passives, the some-type passives and knowledge).
pub(crate) fn passive(skill: Option<Skill>, name: impl Into<String>, if_activate: bool, class: Class) -> Buff {
    let mut core = AdditionCore::new(name, BaseKind::Passive, skill, 0, 0);
    core.if_activate = if_activate;
    Buff::new(core, class)
}
