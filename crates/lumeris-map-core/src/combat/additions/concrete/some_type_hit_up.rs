//! The some-type hit-up passive: same shape as `some_type_avo_up`.

use lumeris_db::skill::Skill;

use super::some_type_avo_up::some_type;
use crate::combat::additions::{Buff, Class};

/// A hit-up passive.
pub fn some_type_hit_up(skill: Option<Skill>, name: impl Into<String>) -> Buff {
    some_type(skill, name, Class::SomeTypeHitUp)
}
