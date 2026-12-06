//! The analysis addition: empty start/end handlers, so only the generic part runs.

use lumeris_db::skill::Skill;

use super::new_buff;
use crate::combat::additions::{Buff, Class};

/// An analysis addition of `lifetime` ms.
pub fn analysis(skill: Option<Skill>, lifetime: i32) -> Buff {
    new_buff("Analysis", skill, lifetime, lifetime, Class::Analysis)
}

/// A lifetime of `i32::MAX`: no timer, lives until removed.
pub fn analysis_permanent(skill: Option<Skill>) -> Buff {
    analysis(skill, i32::MAX)
}
