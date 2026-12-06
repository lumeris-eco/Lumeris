//! The some-type avoid-up passive: a presence marker; its mob types are never read, so only the generic status
//! recalculation and player-info update have an effect.

use lumeris_db::mob::MobType;
use lumeris_db::skill::Skill;

use super::{any_impl, passive};
use crate::combat::additions::{Behavior, Buff, Class};

/// The mob types with their u16 values, in insertion order, shared by the three some-type passives.
#[derive(Debug, Clone, Default)]
pub struct SomeTypeBeh {
    pub mob_types: Vec<(MobType, u16)>,
}

impl SomeTypeBeh {
    /// Adds a mob type; a duplicate is not added and returns `false`, so the caller can stop at that statement.
    pub fn add_mob_type(&mut self, t: MobType, v: u16) -> bool {
        if self.mob_types.iter().any(|&(k, _)| k == t) {
            return false;
        }
        self.mob_types.push((t, v));
        true
    }
}

impl Behavior for SomeTypeBeh {
    any_impl!();
}

/// A some-type passive of `class`: `passive(skill, name, true, class)` with empty start/end.
pub(crate) fn some_type(skill: Option<Skill>, name: impl Into<String>, class: Class) -> Buff {
    let mut b = passive(skill, name, true, class);
    b.beh.push(Box::new(SomeTypeBeh::default()));
    b
}

/// An avoid-up passive.
pub fn some_type_avo_up(skill: Option<Skill>, name: impl Into<String>) -> Buff {
    some_type(skill, name, Class::SomeTypeAvoUp)
}
