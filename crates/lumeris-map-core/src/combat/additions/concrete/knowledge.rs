//! The knowledge passive: its mob types are read on a mob's death for special drops. Start/end are empty.

use lumeris_db::mob::MobType;
use lumeris_db::skill::Skill;

use super::{any_impl, passive};
use crate::combat::additions::{Behavior, Buff, Class};

/// The mob types, read through `Buff::behavior::<KnowledgeBeh>()`.
#[derive(Debug, Clone, Default)]
pub struct KnowledgeBeh {
    pub mob_types: Vec<MobType>,
}

impl Behavior for KnowledgeBeh {
    any_impl!();
}

/// A knowledge passive for `mob_types` (may be empty).
pub fn knowledge(skill: Option<Skill>, name: impl Into<String>, mob_types: &[MobType]) -> Buff {
    let mut b = passive(skill, name, true, Class::Knowledge);
    b.beh.push(Box::new(KnowledgeBeh { mob_types: mob_types.to_vec() }));
    b
}
