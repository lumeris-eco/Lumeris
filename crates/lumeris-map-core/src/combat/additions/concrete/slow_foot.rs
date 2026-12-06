//! The slow-foot debuff: lowers the actor's speed itself rather than `speed_skill`.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AbnormalStatus;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::move_speed_down::{reapply_activity, speed_cut};
use super::{bc, boss_immunity, new_buff, resisted, set_flag};
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior};
use crate::combat::numcast::cast_u16;
use crate::world::World;

/// A slow-foot debuff: resisted by `AbnormalStatus::MoveSpeedDown`, boss immunity `BOSSSlowFootImmune` (30 s).
pub fn slow_foot(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    let l = resisted(w, a, AbnormalStatus::MoveSpeedDown, lifetime);
    let enabled = boss_immunity(w, &skill, a, "BOSSSlowFootImmune", 30000);
    let mut b = new_buff("SlowFoot", skill, l, l, Class::SlowFoot);
    b.core.enabled = enabled;
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// Adds or subtracts `d` on the u16 speed (wrapping) through `set_speed`, which fires the SPEED property update.
fn add_speed(w: &mut World, a: ActorKey, d: u16, sub: bool) {
    if let Ok(x) = w.actor_mut(a) {
        let s = x.speed();
        x.set_speed(if sub { s.wrapping_sub(d) } else { s.wrapping_add(d) });
    }
}

/// Sets `BuffFlag::SpeedDown`, BUFF_CHANGE, and takes the speed cut (kept in the var) off the speed.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::SpeedDown, true);
    bc(w, a);
    let v = speed_cut(w, a);
    c.set_var("SpeedDown", v);
    add_speed(w, a, cast_u16(v), true);
    reapply_activity(w, a);
}

/// Clears `BuffFlag::SpeedDown`, BUFF_CHANGE, and gives the stored cut back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::SpeedDown, false);
    bc(w, a);
    add_speed(w, a, cast_u16(c.var("SpeedDown")), false);
    reapply_activity(w, a);
}
