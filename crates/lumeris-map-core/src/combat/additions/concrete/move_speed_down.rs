//! The move-speed-down debuff.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AbnormalStatus;
use lumeris_db::global::ActorType;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::{bc, boss_immunity, new_buff, resisted, set_flag};
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior};
use crate::combat::numcast::{cast_i32_f32, cast_u16};
use crate::world::World;

/// A move-speed-down debuff: resisted by `AbnormalStatus::MoveSpeedDown`, boss immunity `BOSSImmunitySpeedDown`
/// (30 s).
pub fn move_speed_down(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    let l = resisted(w, a, AbnormalStatus::MoveSpeedDown, lifetime);
    let enabled = boss_immunity(w, &skill, a, "BOSSImmunitySpeedDown", 30000);
    let mut b = new_buff("MoveSpeedDown", skill, l, l, Class::MoveSpeedDown);
    b.core.enabled = enabled;
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// 80% of the actor's speed, truncated to i32.
pub(super) fn speed_cut(w: &World, a: ActorKey) -> i32 {
    w.resolve(a).map_or(0, |x| cast_i32_f32(f32::from(x.actor.speed()) * 0.8f32))
}

/// For a mob, sets its current AI activity again (the `reapply_activity` hook), so the AI picks up the new speed.
pub(super) fn reapply_activity(w: &mut World, a: ActorKey) {
    if w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Mob) {
        (crate::hooks::hooks().ai.reapply_activity)(w, a);
    }
}

/// Sets `BuffFlag::SpeedDown`, BUFF_CHANGE, and takes the speed cut (kept in the var, as u16) off `speed_skill`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::SpeedDown, true);
    bc(w, a);
    let v = speed_cut(w, a);
    c.set_var("SpeedDown", v);
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_sub(i32::from(cast_u16(v)));
    }
    reapply_activity(w, a);
}

/// Clears `BuffFlag::SpeedDown`, BUFF_CHANGE, and gives the stored cut back to `speed_skill`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::SpeedDown, false);
    bc(w, a);
    let v = c.var("SpeedDown");
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_add(i32::from(cast_u16(v)));
    }
    reapply_activity(w, a);
}
