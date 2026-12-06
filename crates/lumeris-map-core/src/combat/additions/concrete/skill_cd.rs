//! Skill cooldown additions: plain buffs of their own kind (`BaseKind::SkillCd`).

use lumeris_db::skill::Skill;

use crate::combat::additions::{AdditionCore, BaseKind, Buff, Class};

/// A skill cooldown: period = lifetime.
pub fn skill_cd(skill: Option<Skill>, name: impl Into<String>, lifetime: i32) -> Buff {
    skill_cd_period(skill, name, lifetime, lifetime)
}

/// A skill cooldown with its own period.
pub fn skill_cd_period(skill: Option<Skill>, name: impl Into<String>, lifetime: i32, period: i32) -> Buff {
    Buff::new(AdditionCore::new(name, BaseKind::SkillCd, skill, lifetime, period), Class::SkillCd)
}
