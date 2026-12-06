//! `AiHooks` bodies, routed by `HandlerKind`: Mob and Pet run the mob engine here, Partner goes to
//! `partner_ai::events`, and skill actors (`HandlerKind::Skill`) fire their trap on a RUN move start.

use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_map_core::combat::MobAiState;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::events::{EventType, MapEventArgs};
use lumeris_map_core::hooks::SpawnAi;
use lumeris_map_core::world::{HandlerKind, World};

use super::cast::CastOutcome;
use super::{Activity, events, obj, obj_mut, runner};

fn kind(w: &World, k: ActorKey) -> Option<HandlerKind> {
    w.resolve(k).map(|a| a.rt.handler)
}

/// `a` appears to a mob or pet (or a partner, which `partner_ai` handles).
pub fn on_actor_appears(w: &mut World, me: ActorKey, a: ActorKey) {
    match kind(w, me) {
        Some(HandlerKind::Mob) => events::mob_appears(w, me, a),
        Some(HandlerKind::Pet) => {
            let owner = events::pet_owner(w, me);
            events::pet_appears(w, me, a, owner);
        }
        Some(HandlerKind::Partner) => crate::partner_ai::events::on_actor_appears(w, me, a),
        _ => {}
    }
}

/// `a` disappears from a mob, pet or partner.
pub fn on_actor_disappears(w: &mut World, me: ActorKey, a: ActorKey) {
    match kind(w, me) {
        Some(HandlerKind::Mob) => events::mob_disappears(w, me, a, None),
        Some(HandlerKind::Pet) => {
            let owner = events::pet_owner(w, me);
            // a pet without an owner only forgets `a`; its hate table is left as is
            if owner.is_some() {
                events::mob_disappears(w, me, a, owner);
            } else if let Ok(x) = w.actor_mut(me) {
                x.visible_actors.retain(|&v| v != a.id);
            }
        }
        Some(HandlerKind::Partner) => crate::partner_ai::events::on_actor_disappears(w, me, a),
        _ => {}
    }
}

/// `a` starts a move seen by `me` (RUN moves only): nothing for Mob/Pet/Partner; a skill actor fires its trap.
pub fn on_actor_starts_moving(w: &mut World, me: ActorKey, a: ActorKey, _pos: [i16; 3], _dir: u16, _speed: u16) {
    if kind(w, me) == Some(HandlerKind::Skill) {
        crate::kit::trap::on_actor_move(w, me, a);
    }
}

/// `a` stops moving: a mob fires its Moving callback.
pub fn on_actor_stops_moving(w: &mut World, me: ActorKey, _a: ActorKey, _pos: [i16; 3], _dir: u16, _speed: u16) {
    if kind(w, me) == Some(HandlerKind::Mob) {
        events::fire_callback(w, me, MobCallbackKind::Moving, true);
    }
}

/// Every other event a Mob/Pet/Partner/Skill handler sees.
pub fn on_map_event(w: &mut World, ev: EventType, me: ActorKey, a: ActorKey, arg: Option<&MapEventArgs>) {
    if kind(w, me) == Some(HandlerKind::Partner) {
        return crate::partner_ai::events::on_map_event(w, ev, me, a, arg);
    }
    let Some(MapEventArgs::Skill(arg)) = arg else { return };
    match (kind(w, me), ev) {
        (Some(HandlerKind::Mob), EventType::Skill) => {
            let _ = events::on_seen_skill_use(w, me, arg);
            events::fire_callback(w, me, MobCallbackKind::SkillUsing, true);
        }
        // an `Err` from `on_seen_skill_use` skips the Attacking callback
        (Some(HandlerKind::Mob), EventType::Attack) if events::on_seen_skill_use(w, me, arg).is_ok() => {
            events::fire_callback(w, me, MobCallbackKind::Attacking, true);
        }
        _ => {}
    }
}

/// The actor is deleted: a mob pauses its AI; Pet/Partner also clear their view.
pub fn on_delete(w: &mut World, me: ActorKey) {
    match kind(w, me) {
        Some(HandlerKind::Mob) => events::pause(w, me),
        Some(HandlerKind::Pet) => {
            if let Ok(x) = w.actor_mut(me) {
                x.visible_actors.clear();
            }
            events::pause(w, me);
        }
        Some(HandlerKind::Partner) => crate::partner_ai::events::on_delete(w, me),
        _ => {}
    }
}

/// `Some(activity == Busy)` for an actor with a mob AI.
pub fn ai_busy(w: &World, me: ActorKey) -> Option<bool> {
    obj(w, me).map(|o| o.activity == Activity::Busy)
}

/// The first attacker of the mob.
pub fn first_attacker(w: &World, me: ActorKey) -> Option<ActorKey> {
    obj(w, me)?.st.first_attacker
}

/// The damage-table entry of `id` on the mob.
pub fn damage_by(w: &World, me: ActorKey, id: ActorId) -> Option<i32> {
    obj(w, me)?.st.damage_table.get(&id).copied()
}

/// Attaches a new mob AI with the spawn settings.
pub fn init_spawned(w: &mut World, me: ActorKey, ai: SpawnAi) {
    events::init_spawned(w, me, ai);
}

/// The mob was hit by `s` for `damage`.
pub fn on_attacked(w: &mut World, me: ActorKey, s: ActorKey, damage: i32) {
    events::on_attacked(w, me, s, damage);
}

/// Starts the mob AI.
pub fn start(w: &mut World, me: ActorKey) {
    events::start(w, me);
}

/// Pauses the mob AI.
pub fn pause(w: &mut World, me: ActorKey) {
    events::pause(w, me);
}

/// Creates the map's AI runner.
pub fn ensure_runner(w: &mut World, map: u32) {
    runner::ensure_runner(w, map);
}

/// Removes the map's AI runner.
pub fn drop_runner(w: &mut World, map: u32) {
    runner::drop_runner(w, map);
}

/// Deletes the map's spawned mobs.
pub fn destroy_map_spawns(w: &mut World, map: u32) {
    events::destroy_map_spawns(w, map);
}

/// Takes the mob out of its runner only.
pub fn remove_ai(w: &mut World, me: ActorKey) {
    events::remove_ai(w, me);
}

/// Casts skill `id` at level `lv`; true = the cast started. A silent abort returns false, so the AutoCast caller
/// frees the mob (task key and CannotMove); the non-PC/MOB AutoCast caster and a cancelled SkillCast run the same
/// cleanup in their own modules.
pub fn cast_skill(w: &mut World, me: ActorKey, id: u32, lv: u8, target: u32, x: i16, y: i16) -> bool {
    super::cast::cast_skill(w, me, id, lv, target, x, y) == CastOutcome::Cast
}

/// Whether the mob may attack now.
pub fn can_attack(w: &World, me: ActorKey) -> bool {
    super::can_attack(w, me)
}

/// `&MobAiObj::st` by downcast.
pub fn state(w: &World, me: ActorKey) -> Option<&MobAiState> {
    obj(w, me).map(|o| &o.st)
}

/// `&mut MobAiObj::st` by downcast.
pub fn state_mut(w: &mut World, me: ActorKey) -> Option<&mut MobAiState> {
    obj_mut(w, me).map(|o| &mut o.st)
}

/// The live AI mode flags of the mob.
pub fn mode_mask(w: &World, me: ActorKey) -> Option<i32> {
    super::obj(w, me).map(|o| o.mode.ai)
}

/// Sets or clears one AI mode flag of the mob.
pub fn set_mode_mask(w: &mut World, me: ActorKey, mask: usize, on: bool) {
    super::set_mode_mask(w, me, mask, on);
}

/// Re-applies the current activity (after a speed change).
pub fn reapply_activity(w: &mut World, me: ActorKey) {
    super::reapply_activity(w, me);
}
