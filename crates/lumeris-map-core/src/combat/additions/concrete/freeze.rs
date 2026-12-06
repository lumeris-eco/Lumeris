//! The freeze debuff, name `Frozen`. It ticks every second but has no update handler.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{AbnormalStatus, Element};
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::{bc, boss_immunity, new_buff, resisted, set_flag};
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior, has};
use crate::world::World;

const VAR: &str = "WaterFrozenElement";

/// A freeze debuff: resisted by `AbnormalStatus::Frozen`, period 1000, boss immunity `BOSSFrozenImmune`
/// (30 s); disabled while `DebuffDef` is present.
pub fn freeze(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    let l = resisted(w, a, AbnormalStatus::Frozen, lifetime);
    let mut enabled = boss_immunity(w, &skill, a, "BOSSFrozenImmune", 30000);
    if has(w, a, "DebuffDef") {
        enabled = false;
    }
    let mut b = new_buff("Frozen", skill, l, 1000, Class::Freeze);
    b.core.enabled = enabled;
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// Sets `BuffFlag::Frozen`, BUFF_CHANGE, Water element +100 (the old value kept in the variable), cancels the cast.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Frozen, true);
    bc(w, a);
    let Ok(x) = w.actor_mut(a) else { return };
    c.set_var(VAR, x.elements[Element::Water]);
    x.elements[Element::Water] = x.elements[Element::Water].wrapping_add(100);
    crate::combat::skill::cancel_skill_cast(w, a);
}

/// Clears the speed cut and `BuffFlag::Frozen`, BUFF_CHANGE, restores the Water element.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.speed_cut = 0;
    }
    set_flag(w, a, BuffFlag::Frozen, false);
    bc(w, a);
    if let Ok(x) = w.actor_mut(a) {
        x.elements[Element::Water] = c.var(VAR);
    }
}
