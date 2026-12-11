//! Quest packets, counters and timers.

use chrono::{NaiveDateTime, TimeDelta};
use lumeris_db::data::gd;
use lumeris_db::global::DATETIME_MIN;
use lumeris_db::ids::ActorKey;
use lumeris_db::quest::{
    QUEST_STATUS_COMPLETED, QUEST_STATUS_FAILED, QUEST_TYPE_HUNT, QUEST_TYPE_TRANSPORT, Quest,
    QuestInfo,
};
use lumeris_lib::Packet;

use crate::ids::{SessionId, TaskId};
use crate::packets::quest as P;
use crate::sched::MapTask;
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::{HErr, HResult};

/// (name, due ms, period ms) of the quest time task.
pub const QUEST_TIME: (&str, i32, i32) = ("QuestTime", 60_000, 60_000);

/// Sends the quest time every minute while a quest exists.
pub struct QuestTime {
    pub pc: ActorKey,
}

impl MapTask for QuestTime {
    fn name(&self) -> &str {
        QUEST_TIME.0
    }

    fn call(&mut self, w: &mut World, _me: TaskId) -> HResult {
        if let Some(sid) = w.session_of(self.pc) {
            send_quest_time(w, sid);
        }
        Ok(())
    }
}

pub fn now() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}

/// The whole duration in hours, fractional.
fn total_hours(d: TimeDelta) -> f64 {
    d.num_milliseconds() as f64 / 3_600_000.0
}

/// The session PC's quest with its static row; `None` when the row is missing.
fn quest_of(w: &World, sid: SessionId) -> Option<(ActorKey, Quest, &'static QuestInfo)> {
    let k = w.session_pc(sid).ok()?;
    let q = w.pc(k).ok()?.quest.clone()?;
    let info = gd().quests.get(q.id)?;
    Some((k, q, info))
}

fn set_quest(w: &mut World, k: ActorKey, f: impl FnOnce(&mut Quest)) {
    if let Some(q) = w.pc_mut(k).ok().and_then(|p| p.quest.as_mut()) {
        f(q);
    }
}

/// Handles c-quest-detail-request (0x1991).
pub fn on_quest_detail_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = P::parse_u32(&p.data)?;
    let Some(q) = gd().quests.get(id) else {
        return Ok(());
    };
    let npc = |id: u32| {
        gd().npcs
            .get(id)
            .map_or((0, " "), |n| (n.map_id, n.name.as_str()))
    };
    let ((m2, n2), (m3, n3)) = (npc(q.npc_source), npc(q.npc_destination));
    let d = P::QuestDetail {
        kind: q.quest_type,
        name: &q.name,
        npc_maps: [0, m2, m3],
        npc_names: [" ", n2, n3],
        maps: q.map_id,
        items: q.object_id,
        amounts: q.count.map(|c| c as u32),
        time: q.time_limit,
    };
    w.send(sid, P::quest_detail(&d));
    Ok(())
}

/// Handles c-quest-select (0x1965). intentional (client-visible): a 0 reply leaves the list wait installed.
pub fn on_quest_select(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    use crate::script::pending::{Pending, resolve_pending};
    let id = P::parse_u32(&p.data)?;
    resolve_pending(w, sid, |s| match s {
        Pending::QuestSelect(tx) if id != 0 => {
            let _ = tx.send(id);
            Ok(())
        }
        other => Err(other),
    });
    Ok(())
}

/// Sends the quest info; npc1 is the raw current event id.
pub fn send_quest_info(w: &mut World, sid: SessionId) {
    let Some((_, q, info)) = quest_of(w, sid) else {
        return;
    };
    let cur = w.session(sid).map_or(0, |s| s.script.current_event_id);
    let a = P::QuestActivate {
        quest: q.id,
        npcs: [cur, info.npc_source, info.npc_destination],
        status: q.status,
        maps: info.map_id,
        items: info.object_id,
        amounts: info.count.map(|c| c as u32),
        time: info.time_limit,
        exp: info.exp,
        jexp: info.jexp,
        gold: info.gold,
    };
    w.send(sid, P::quest_activate(&a));
}

/// Sends the quest points and the hours to the next reset; also sent on a quest point property update.
pub fn send_quest_points(w: &mut World, sid: SessionId) {
    send_quest_points_with(w, sid, now);
}

/// `clock` is read at each point that needs the current time, in a fixed order (tests pass a scripted clock).
pub fn send_quest_points_with(
    w: &mut World,
    sid: SessionId,
    mut clock: impl FnMut() -> NaiveDateTime,
) {
    let Ok(k) = w.session_pc(sid) else { return };
    let c = crate::config::cfg();
    let hours_of = |n: i32| TimeDelta::try_hours(i64::from(n)).unwrap_or_default();
    let acct = w
        .session(sid)
        .ok()
        .and_then(|s| s.account.as_ref())
        .and_then(|a| a.quest_reset_time)
        .unwrap_or(DATETIME_MIN);
    let Ok(pc) = w.pc_mut(k) else { return };
    let mut new_acct = None;
    let reset = if pc.quest_next_reset_time > clock() {
        total_hours(pc.quest_next_reset_time - clock())
    } else {
        let hours = total_hours(clock() - pc.quest_next_reset_time) as i32;
        if hours > 24000 {
            pc.quest_next_reset_time = clock() + hours_of(c.quest_update_time);
        } else if acct <= pc.quest_next_reset_time {
            // integer division; a quest update time of 0 counts as 1 h instead of dividing by zero
            let k = hours / c.quest_update_time.max(1) + 1;
            let add = k.wrapping_mul(c.quest_update_amount) as u16;
            let mut rem = pc.quest_remaining().wrapping_add(add);
            if i32::from(rem) > c.quest_points_max {
                rem = c.quest_points_max as u16;
            }
            pc.set_quest_remaining(rem);
            pc.quest_next_reset_time += hours_of(k.wrapping_mul(c.quest_update_time));
            new_acct = Some(pc.quest_next_reset_time);
        } else {
            pc.quest_next_reset_time = acct;
        }
        total_hours(pc.quest_next_reset_time - clock())
    };
    let points = pc.quest_remaining();
    if let Some(t) = new_acct
        && let Some(a) = w.session_mut(sid).ok().and_then(|s| s.account.as_mut())
    {
        a.quest_reset_time = Some(t);
    }
    // intentional (client-visible): the f64 hours go to u32 through a 64-bit integer, so they wrap instead of
    // saturating.
    w.send(sid, P::quest_point(points, (reset as i64) as u32));
}

/// Sends the quest count; reaching the target count completes a non-transport quest that has not failed.
pub fn send_quest_count(w: &mut World, sid: SessionId) {
    let Some((k, q, info)) = quest_of(w, sid) else {
        return;
    };
    w.send(sid, P::quest_count(q.current_count));
    if q.status != QUEST_STATUS_FAILED
        && q.current_count == info.count
        && info.quest_type != QUEST_TYPE_TRANSPORT
    {
        set_quest(w, k, |q| q.status = QUEST_STATUS_COMPLETED);
        send_quest_status(w, sid);
    }
}

/// Sends the remaining quest time.
pub fn send_quest_time(w: &mut World, sid: SessionId) {
    send_quest_time_at(w, sid, now());
}

pub fn send_quest_time_at(w: &mut World, sid: SessionId, now: NaiveDateTime) {
    let Some((k, q, _)) = quest_of(w, sid) else {
        return;
    };
    let rest = if q.end_time > now {
        (q.end_time - now).num_minutes() as i32
    } else {
        if q.status != QUEST_STATUS_COMPLETED {
            set_quest(w, k, |q| q.status = QUEST_STATUS_FAILED);
            send_quest_status(w, sid);
        }
        0
    };
    w.send(sid, P::quest_rest_time(rest));
}

/// Sends the quest status.
pub fn send_quest_status(w: &mut World, sid: SessionId) {
    if let Some((_, q, _)) = quest_of(w, sid) {
        w.send(sid, P::quest_status(q.status));
    }
}

/// Counts a mob kill for the session's mission first, then for a HUNT quest.
pub fn quest_mob_killed(w: &mut World, sid: SessionId, mob: ActorKey, party: bool) {
    let Some((mob_id, mob_map)) = w
        .actor(mob)
        .ok()
        .and_then(|a| a.as_mob())
        .map(|m| (m.base_data.as_ref().map_or(0, |d| d.id), m.base.map_id))
    else {
        return;
    };
    let Ok(k) = w.session_pc(sid) else { return };
    let Ok(map_id) = w.pc(k).map(|p| p.map_id) else {
        return;
    };
    let (inst, ori) = w
        .maps
        .get(&map_id)
        .map_or((false, 0), |m| (m.inst.is_some(), m.ori_id));
    super::mission::on_mob_killed(w, sid, mob_id, if inst { ori } else { mob_map });

    let Some((_, q, info)) = quest_of(w, sid) else {
        return;
    };
    if info.quest_type != QUEST_TYPE_HUNT || party && !info.party {
        return;
    }
    let m = info.map_id;
    // Dungeon maps (the 60000000 quest map row) are not matched yet.
    let hit = m.contains(&mob_map) || m == [0; 3] || inst && m.contains(&(map_id / 1000 * 1000));
    if !hit {
        return;
    }
    set_quest(w, k, |q| {
        for i in 0..3 {
            if info.object_id[i] == mob_id {
                q.current_count[i] = q.current_count[i].saturating_add(1);
            }
            if info.object_id[i] == 0 && info.count[i] != 0 {
                q.current_count[i] = q.current_count[i].saturating_add(1);
            }
            q.current_count[i] = q.current_count[i].min(info.count[i]);
        }
    });
    let _ = q;
    send_quest_count(w, sid);
}

/// Counts a kill on the PC's unfinished kill-list entries and reports progress as system text.
pub fn event_mob_killed(w: &mut World, sid: SessionId, mob: ActorKey) {
    let Some((mob_id, name)) = w
        .actor(mob)
        .ok()
        .and_then(|a| a.as_mob())
        .and_then(|m| m.base_data.as_ref())
        .map(|d| (d.id, d.name.clone()))
    else {
        return;
    };
    let Ok(k) = w.session_pc(sid) else { return };
    let mut msgs = Vec::new();
    if let Ok(pc) = w.pc_mut(k) {
        for (&id, info) in pc.kill_list.iter_mut().filter(|(_, i)| !i.is_finish) {
            if id == mob_id {
                info.count = info.count.saturating_add(1);
                msgs.push(format!(
                    "Kill quest: Killed {name} ({}/{})",
                    info.count, info.total_count
                ));
                if info.count == info.total_count {
                    msgs.push(format!("Kill quest: Kill {name} completed!"));
                }
            }
            if info.count >= info.total_count {
                info.is_finish = true;
            }
        }
    }
    for m in msgs {
        send_system_text(w, sid, &m);
    }
}

/// The quest part of the enter-map sequence: info, points, count, time, status.
pub fn send_quest_login_burst(w: &mut World, sid: SessionId) {
    send_quest_info(w, sid);
    send_quest_points(w, sid);
    send_quest_count(w, sid);
    send_quest_time(w, sid);
    send_quest_status(w, sid);
}

/// Sends the NPC states of the PC's map at map load: NPC table order, pages of 100. Only NPCs whose state the script
/// or the PC sets are sent: a "hidden" entry hides the NPC in the client even when its data shows it.
pub fn send_npc_states(w: &mut World, sid: SessionId) {
    let Some(pc) = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok()) else {
        return;
    };
    let script_says = w.script.npc_visibility;
    let states: Vec<(u32, bool)> = gd()
        .npcs
        .0
        .iter()
        .filter(|n| n.map_id == pc.map_id)
        .filter_map(|n| Some((n.id, script_says(pc, n.id).or_else(|| pc.npc_states.get(&n.id).copied())?)))
        .collect();
    for page in states.chunks(100) {
        w.send(sid, P::npc_states(page));
    }
}

/// (bgm, weather, sky) of the seasonal map, 0 = none.
pub fn seasonal_map_visuals(map_id: u32) -> (u32, u8, u8) {
    super::seasonal::map_visuals(map_id)
}

/// Activates a quest after the PC's quest is set: info, then the window.
pub fn activate(
    w: &mut World,
    sid: SessionId,
    id: u32,
    time_limit: i32,
    now: NaiveDateTime,
) -> Result<(), HErr> {
    let k = w.session_pc(sid)?;
    let end_time = if time_limit >= 0 {
        now + TimeDelta::try_minutes(i64::from(time_limit)).unwrap_or_default()
    } else {
        chrono::NaiveDate::from_ymd_opt(9999, 1, 1)
            .and_then(|d| d.and_hms_opt(0, 0, 0))
            .unwrap_or(now)
    };
    w.pc_mut(k)?.quest = Some(Quest {
        id,
        status: lumeris_db::quest::QUEST_STATUS_OPEN,
        end_time,
        current_count: [0; 3],
    });
    send_quest_info(w, sid);
    w.send(sid, P::quest_window());
    Ok(())
}
