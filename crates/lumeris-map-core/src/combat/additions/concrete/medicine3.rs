//! The SP potion over time (body shared with `medicine1.rs`).

use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::medicine1::{Res, medicine};
use crate::combat::additions::Buff;
use crate::world::World;

/// An SP potion over time.
pub fn medicine3(w: &World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    medicine(w, skill, a, lifetime, Res::Sp)
}
