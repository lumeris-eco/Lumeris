//! The blood-leech addition: HP drain on hit at `rate`.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::{any_impl, bc, new_buff, set_flag};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::world::World;

/// The drain rate, read by the damage pipeline through `Buff::behavior`.
#[derive(Debug, Clone, Copy)]
pub struct BloodLeechBeh {
    pub rate: f32,
}

impl Behavior for BloodLeechBeh {
    /// Sets `BuffFlag::HPDrain3RD`, clears `BuffFlag::SPDrain3RD`, BUFF_CHANGE.
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::HPDrain3RD, true);
        set_flag(w, a, BuffFlag::SPDrain3RD, false);
        bc(w, a);
    }
    /// Clears `BuffFlag::HPDrain3RD`, BUFF_CHANGE.
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::HPDrain3RD, false);
        bc(w, a);
    }
    any_impl!();
}

/// A blood-leech addition of `lifetime` ms draining at `rate`.
pub fn blood_leech(skill: Option<Skill>, lifetime: i32, rate: f32) -> Buff {
    let mut b = new_buff("BloodLeech", skill, lifetime, lifetime, Class::BloodLeech);
    b.beh.push(Box::new(BloodLeechBeh { rate }));
    b
}
