//! Plain buffs with no handlers of their own; start/end/update are the generic lifecycle's.

use lumeris_db::skill::Skill;

use super::new_buff;
use crate::combat::additions::{Buff, Class};

/// A plain buff: period = lifetime.
pub fn default_buff(skill: Option<Skill>, name: impl Into<String>, lifetime: i32) -> Buff {
    new_buff(name, skill, lifetime, lifetime, Class::DefaultBuff)
}

/// A plain buff with its own period.
pub fn default_buff_period(skill: Option<Skill>, name: impl Into<String>, lifetime: i32, period: i32) -> Buff {
    new_buff(name, skill, lifetime, period, Class::DefaultBuff)
}
