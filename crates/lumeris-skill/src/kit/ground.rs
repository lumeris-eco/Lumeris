//! Placed skill actors: an `ActorSkill` for the caster is created, positioned, given an event handler, registered,
//! made visible and announced with `on_actor_visibility_change`; the SKILL event is broadcast from the placement;
//! `delete_actor` removes it at the end. The ticking body is a [`crate::kit::Ticker`] in the
//! skill file. RNG: none.

use lumeris_db::actor::{Actor, ActorEvent, ActorEventType, ActorSkill};
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;
use lumeris_map_core::events::{EventType, MapEventArgs, SkillArg};
use lumeris_map_core::script::registry::DynamicEvent;
use lumeris_map_core::world::actors::{current_key, delete_actor, drop_actor, insert_actor, register_actor};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_map_core::world::visibility::on_actor_visibility_change;
use lumeris_map_core::world::{HandlerKind, World};

/// Places an `ActorSkill` of `caster` at `(x, y)` on `map_id` and shows it. `handler` is `HandlerKind::Null` for a
/// placement without events, `HandlerKind::Skill` for one that reacts to actors (traps); `sight` is its sight range.
/// Returns the registered key (registration assigns the id).
#[allow(clippy::too_many_arguments)]
pub fn place(
    w: &mut World,
    skill: Skill,
    caster: ActorKey,
    map_id: u32,
    x: i16,
    y: i16,
    handler: HandlerKind,
    sight: u32,
) -> Option<ActorKey> {
    let mut a = Actor::Skill(Box::new(ActorSkill::new(skill, caster)));
    a.map_id = map_id;
    a.x = x;
    a.y = y;
    a.sight_range = sight;
    place_actor(w, a, handler)
}

/// `place` of an actor built by the caller (fields the appear packet carries, such as the speed, set before).
pub fn place_actor(w: &mut World, a: Actor, handler: HandlerKind) -> Option<ActorKey> {
    let map_id = a.map_id;
    let k = insert_actor(w, a, handler);
    if !register_actor(w, k, map_id) {
        drop_actor(w, k);
        return None;
    }
    let k = current_key(w, k)?;
    w.actor_mut(k).ok()?.invisible = false;
    on_actor_visibility_change(w, k);
    Some(k)
}

/// Sends the SKILL event with `arg` to every actor that can see the placement (`to_src`: the caster too).
pub fn send_skill(w: &mut World, actor: ActorKey, arg: &SkillArg, to_src: bool) {
    broadcast(w, EventType::Skill, Some(&MapEventArgs::Skill(Box::new(arg.clone()))), actor, to_src);
}

/// Removes the placement from its map; it is also dropped from the world, as nothing refers to it any more. A
/// placement that is already gone is ignored.
pub fn remove(w: &mut World, actor: ActorKey) {
    delete_actor(w, actor);
    drop_actor(w, actor);
}

/// The shared event-actor placement of the camp and rope skills: at the cast cell on the caster's map, the event id is
/// `free_id_since(pattern, max)`, a clone of the pattern event when it exists, type, title, the item event handler,
/// registered and shown. Returns the registered key.
pub fn place_event(w: &mut World, s: ActorKey, arg: &SkillArg, pattern: u32, max: u32, ty: ActorEventType, title: String) -> Option<ActorKey> {
    let (char_id, map_id) = w.pc(s).ok().map(|p| (p.char_id, p.map_id))?;
    let (x, y) = crate::kit::area::ground(w, s, arg)?;
    let event_id = w.script.registry.free_id_since(pattern, max);
    let mut ev = ActorEvent::new(char_id);
    ev.event_id = event_id;
    ev.event_type = ty;
    ev.set_title(title);
    let mut a = Actor::Event(Box::new(ev));
    a.map_id = map_id;
    a.x = x;
    a.y = y;
    let k = insert_actor(w, a, HandlerKind::Item);
    if !register_actor(w, k, map_id) {
        drop_actor(w, k);
        return None;
    }
    let k = current_key(w, k)?;
    if let Some(def) = w.script.registry.get(pattern) {
        w.script.registry.insert_dynamic(event_id, DynamicEvent { def, actor: k });
    }
    w.actor_mut(k).ok()?.invisible = false;
    on_actor_visibility_change(w, k);
    Some(k)
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};

    use super::*;

    #[test]
    fn place_shows_and_remove_hides() {
        let mut t = TestWorld::new();
        let (sid, pc) = crate::kit::area::tests::pc_at(&mut t, 10050, 10050);
        t.sent(sid);
        let k = place(&mut t.w, Skill::default(), pc, FIXTURE_MAP, 10150, 10050, HandlerKind::Null, 0);
        let k = k.expect("placed");
        let a = t.w.actor(k).expect("live");
        assert_eq!((a.x, a.y, a.invisible, a.map_id), (10150, 10050, false, FIXTURE_MAP));
        assert!(matches!(a, Actor::Skill(s) if s.caster == pc));
        assert!(!t.sent(sid).is_empty(), "the PC sees the placement appear");
        send_skill(&mut t.w, k, &SkillArg::default(), false);
        remove(&mut t.w, k);
        assert!(t.w.resolve(k).is_none());
        remove(&mut t.w, k);
    }
}
