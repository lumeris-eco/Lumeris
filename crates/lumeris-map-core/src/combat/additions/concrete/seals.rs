//! The seals addition: stacks up to 5 seals on the actor.

use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::new_buff;
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior};
use crate::world::World;

/// A seals addition of `lifetime` ms.
pub fn seals(skill: Option<Skill>, lifetime: i32) -> Buff {
    let mut b = new_buff("Seals", skill, lifetime, lifetime, Class::Seals);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// Adds a seal (at most 5) and clears `is_seals`.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        if x.seals < 5 {
            x.seals += 1;
        }
        x.is_seals = 0;
    }
}

/// Resets the seals to 0 unless `is_seals` was set in the meantime.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a)
        && x.is_seals == 0
    {
        x.seals = 0;
    }
}
