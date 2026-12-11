//! Event navigation window.

use lumeris_db::actor::ActorPc;
use lumeris_db::data::gd;
use lumeris_db::navi::NaviSubject;
use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::quest as P;
use crate::world::World;

/// The PC facts a navigation requirement reads.
pub fn subject(pc: &ActorPc) -> NaviSubject {
    NaviSubject {
        race: pc.race as i32,
        gender: pc.gender as i32,
        job: i32::from(pc.job.0),
        job_basic: i32::from(pc.job_basic().0),
        level: pc.level(),
        rebirth: pc.rebirth(),
    }
}

/// Sends a navigation category: events by id, at most 18; an event that fails its requirement is sent with the Show
/// bit cleared.
pub fn send_navi_category(w: &mut World, sid: SessionId, category: u32) {
    let Some(pc) = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok()) else {
        return;
    };
    let Some(cat) = pc.navi.categories.get(&category) else {
        return;
    };
    let s = subject(pc);
    let rows: Vec<P::NaviRow> = cat
        .events
        .iter()
        .take(18)
        .map(|(&id, e)| {
            let visible = gd().navi.is_visible(category, id, &s, &pc.navi);
            (
                if visible { e.state } else { e.state & 0xFE },
                e.display_steps,
                e.finished_steps,
            )
        })
        .collect();
    if cat.events.len() > 18 {
        tracing::warn!(
            "S_NAVI_LIST: category {category} has {} events, client only accepts 18 per packet; extra ones truncated",
            cat.events.len()
        );
    }
    w.send(sid, P::navi_list(category, &rows));
}

/// Sends s-navi-progress-up for `navi_id`: the owning event's masks, or (1, 0) for an unknown step.
pub fn send_navi_progress(w: &mut World, sid: SessionId, navi_id: u32) {
    let Some(pc) = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok()) else {
        return;
    };
    let (d, f) = pc
        .navi
        .event_of(navi_id)
        .map_or((1, 0), |(_, e)| (e.display_steps, e.finished_steps));
    w.send(sid, P::navi_progress_up(navi_id, d, f));
}

/// Sends s-navi-progress-up for the current step (first displayed, unfinished) of every shown event under way: the
/// client draws a step's target marker only after this packet, and forgets it on a map change.
pub fn send_current_steps(w: &mut World, sid: SessionId) {
    let Some(pc) = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok()) else {
        return;
    };
    let rows: Vec<(u32, u32, u32, u32)> = pc
        .navi
        .categories
        .values()
        .flat_map(|c| c.events.values())
        // only events under way: the client takes the last step sent as its target, and untouched events are many
        .filter(|e| e.state & 1 != 0 && e.finished_steps != 0)
        .filter_map(|e| {
            let (&step, &id) = e.steps.iter().find(|(s, _)| e.step_display(**s) && !e.step_finished(**s))?;
            Some((id, step, e.display_steps, e.finished_steps))
        })
        .collect();
    // the client draws a marker when a step turns displayed, so the step is sent hidden first
    for (id, step, d, f) in rows {
        w.send(sid, P::navi_progress_up(id, d & !lumeris_db::navi::step_bit(step), f));
        w.send(sid, P::navi_progress_up(id, d, f));
    }
}

/// Handles c-navi-open (0x1EAA).
pub fn on_navi_open(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    send_navi_category(w, sid, P::parse_navi_id(&p.data, 1));
    send_current_steps(w, sid); // the client knows the events only from here on, so the markers follow the list
    Ok(())
}

/// Handles c-navi-list-request (0x1EAB), the window-close notification; a reply would reopen the window.
pub fn on_navi_list_request(_w: &mut World, _sid: SessionId, _p: &mut Packet) -> HResult {
    Ok(())
}

/// Handles c-navi-category (0x1EAC).
pub fn on_navi_category(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    send_navi_category(w, sid, P::parse_navi_id(&p.data, 1));
    send_current_steps(w, sid); // the client knows the events only from here on, so the markers follow the list
    Ok(())
}

/// Handles c-navi-select (0x1EAE).
pub fn on_navi_select(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = P::parse_navi_id(&p.data, 0);
    let known = w
        .session_pc(sid)
        .ok()
        .and_then(|k| w.pc(k).ok())
        .is_some_and(|pc| pc.navi.unique_steps.contains_key(&id));
    if known {
        send_navi_progress(w, sid, id);
    }
    Ok(())
}
