//! The invisibility addition.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::{alive, bc, new_buff, set_flag};
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior};
use crate::combat::skill_util::show_effect_by_actor;
use crate::events::EventType;
use crate::world::World;
use crate::world::broadcast::broadcast;

/// An invisibility of `lifetime` ms, ticking every 2000 ms.
pub fn invisible(skill: Option<Skill>, lifetime: i32) -> Buff {
    let mut b = new_buff("Invisible", skill, lifetime, 2000, Class::Invisible);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() }));
    b
}

/// Disappears for viewers, effect 4102, sets `BuffFlag::Transparent`, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    broadcast(w, EventType::Disappear, None, a, false);
    show_effect_by_actor(w, a, 4102);
    set_flag(w, a, BuffFlag::Transparent, true);
    bc(w, a);
}

/// Appears again for viewers, clears `BuffFlag::Transparent`, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    broadcast(w, EventType::Appear, None, a, false);
    set_flag(w, a, BuffFlag::Transparent, false);
    bc(w, a);
}

/// One tick: effect 4238 at the PC once per online same-party PC within 1000
/// (itself included).
fn update(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if !alive(w, a) {
        return;
    }
    let Some(party) = w.pc(a).ok().and_then(|p| p.party_id).filter(|id| w.social.parties.contains_key(id)) else {
        return;
    };
    let near = crate::world::spatial::get_actors_area(w, a, 1000, true, true);
    for k in near {
        if w.pc(k).is_ok_and(|pm| pm.online && pm.party_id == Some(party)) {
            show_effect_by_actor(w, a, 4238);
        }
    }
}
