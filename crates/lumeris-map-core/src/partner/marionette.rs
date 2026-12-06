//! Marionette activation, deactivation and item use.

use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;

use crate::events::EventType;
use crate::hooks::hooks;
use crate::world::World;
use crate::world::broadcast::broadcast;

fn skill_ids(m: &lumeris_db::marionette::Marionette) -> Vec<u32> {
    m.skills
        .iter()
        .map(|&s| u32::from(s))
        .filter(|&s| gd().skills.get_skill(s, 1).is_some())
        .collect()
}

/// Activates marionette `id`. With `duration` a running marionette ends and its timer restarts; without it only the
/// skills are swapped. `delay` sets the next allowed use (60% of the delay with `MarioTimeUp`).
pub fn marionette_activate(w: &mut World, pc: ActorKey, id: u32, delay: bool, duration: bool) {
    let Some(m) = gd().marionettes.get(id).cloned() else {
        return;
    };
    let has_task = w
        .actor_rt(pc)
        .is_ok_and(|rt| rt.tasks.contains_key("Marionette"));
    if has_task && duration {
        deactivate(w, pc, false);
        w.remove_task(pc, "Marionette");
    }
    if !duration && let Some(old) = w.pc(pc).ok().and_then(|p| p.marionette.clone()) {
        for s in skill_ids(&old) {
            (hooks().skill.remove_skill)(w, pc, s);
        }
        (hooks().skill.cast_passive_skills)(w, pc);
    }
    if !w
        .actor_rt(pc)
        .is_ok_and(|rt| rt.tasks.contains_key("Marionette"))
    {
        super::tasks::start_marionette(w, pc, m.duration.saturating_mul(1000));
    }
    let time_up = delay && crate::combat::additions::has(w, pc, "MarioTimeUp");
    let Ok(p) = w.pc_mut(pc) else { return };
    if delay {
        let secs = if time_up {
            (f64::from(m.delay) * 0.6) as i32
        } else {
            m.delay
        };
        p.next_marionette_time = super::now() + chrono::TimeDelta::seconds(i64::from(secs));
    }
    let ids = skill_ids(&m);
    p.marionette = Some(m);
    broadcast(w, EventType::CharInfoUpdate, None, pc, true);
    for s in ids {
        let known = w.pc(pc).is_ok_and(|p| p.skills.contains_key(&s));
        if !known {
            // the skill hook casts passive ones on self
            (hooks().skill.add_skill_nosave)(w, pc, s, 1);
        }
    }
    super::pc_calc(w, pc, true);
}

/// Ends the active marionette (item hook).
pub fn marionette_deactivate(w: &mut World, pc: ActorKey) {
    deactivate(w, pc, false);
}

/// Ends the active marionette; `disconnecting` skips the broadcast and the client refresh. The task is the caller's.
pub(crate) fn deactivate(w: &mut World, pc: ActorKey, disconnecting: bool) {
    let Some(m) = w.pc_mut(pc).ok().and_then(|p| p.marionette.take()) else {
        return;
    };
    if !disconnecting {
        broadcast(w, EventType::CharInfoUpdate, None, pc, true);
    }
    for s in skill_ids(&m) {
        (hooks().skill.remove_skill)(w, pc, s);
    }
    (hooks().skill.cast_passive_skills)(w, pc);
    crate::status_calc::calc_status(w, pc);
    if !disconnecting && let Some(sid) = w.session_of(pc) {
        crate::pc::info::send_player_info(w, sid);
        crate::social::chat::send_motion(w, sid, lumeris_db::global::MotionType::JOY, 0);
    }
}

/// Item use of a marionette, a 3-way branch: activate when none is active; without `ChangeMarionette` end the active
/// one; with it swap to `id`, keeping the running timer.
pub fn marionette_use(w: &mut World, pc: ActorKey, id: u32) {
    let active = w.pc(pc).is_ok_and(|p| p.marionette.is_some());
    if !active {
        marionette_activate(w, pc, id, true, true);
    } else if !crate::combat::additions::has(w, pc, "ChangeMarionette") {
        deactivate(w, pc, false);
    } else {
        marionette_activate(w, pc, id, false, false);
    }
}
