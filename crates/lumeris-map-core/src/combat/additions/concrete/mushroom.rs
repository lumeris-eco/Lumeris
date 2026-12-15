//! The head mushroom of the Suspicious Mushroom food: a look only, with no other effect.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;

use super::{bc, new_buff, set_flag};
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior};
use crate::world::World;

/// A mushroom on the head for `lifetime` ms (`BuffFlag::Mushroom`).
pub fn mushroom(lifetime: i32) -> Buff {
    let mut b = new_buff("Mushroom", None, lifetime, lifetime, Class::DefaultBuff);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// Sets `BuffFlag::Mushroom`, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Mushroom, true);
    bc(w, a);
}

/// Clears `BuffFlag::Mushroom`, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Mushroom, false);
    bc(w, a);
}
