//! The stone debuff. It ticks every 100 ms but has no update handler.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{AbnormalStatus, Element};
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::{bc, boss_immunity, new_buff, resisted, set_flag};
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior};
use crate::world::World;

const VAR: &str = "StoneFrozenElement";

/// A stone debuff: resisted by `AbnormalStatus::Stone`, period 100, boss immunity `BOSSStoneImmune` (30 s).
pub fn stone(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    let l = resisted(w, a, AbnormalStatus::Stone, lifetime);
    let enabled = boss_immunity(w, &skill, a, "BOSSStoneImmune", 30000);
    let mut b = new_buff("Stone", skill, l, 100, Class::Stone);
    b.core.enabled = enabled;
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// Sets `BuffFlag::Stone`, BUFF_CHANGE, Earth element forced to 100 (the difference kept in the variable), cancels
/// the cast.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Stone, true);
    bc(w, a);
    let Ok(x) = w.actor_mut(a) else { return };
    c.set_var(VAR, 100i32.wrapping_sub(x.elements[Element::Earth]));
    x.elements[Element::Earth] = 100;
    crate::combat::skill::cancel_skill_cast(w, a);
}

/// Clears `BuffFlag::Stone`, BUFF_CHANGE, and takes the stored difference back off the Earth element.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Stone, false);
    bc(w, a);
    if let Ok(x) = w.actor_mut(a) {
        x.elements[Element::Earth] = x.elements[Element::Earth].wrapping_sub(c.var(VAR));
    }
}
