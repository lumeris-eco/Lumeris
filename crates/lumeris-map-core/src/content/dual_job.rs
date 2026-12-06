//! Dual job: the change window, the change confirm and the dual-job info packets.

use lumeris_db::actor::{ActorPc, PlayerDualJobInfo};
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::persist::rows::DualJobRow;
use lumeris_lib::Packet;

use super::flags;
use crate::HResult;
use crate::db_writer::DbJob;
use crate::hooks::hooks;
use crate::ids::SessionId;
use crate::packets::content as pk;
use crate::pc::info::send_player_info;
use crate::world::World;

/// Handles the dual-job window close (0x22CF): clears the window flag.
pub fn on_dual_job_window_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(f) = flags(w, sid) {
        f.change_dual_job = false;
    }
    Ok(())
}

/// Decodes the dual-job change confirm in full before any state changes: job id i16 at 2 (must fit 0..=255),
/// count u8 at 4, i16 skill ids from 5 (-1 = none). `None` for a short or out-of-range packet.
pub fn decode_confirm(p: &mut Packet) -> Option<(u8, Vec<u32>)> {
    let id = u8::try_from(p.get_i16_at(2).ok()?).ok()?;
    let n = p.get_u8_at(4).ok()?;
    let mut skills = Vec::with_capacity(usize::from(n));
    for i in 0..usize::from(n) {
        match p.get_i16_at(5 + 2 * i).ok()? {
            -1 => skills.push(0),
            s => skills.push(u32::try_from(s).ok()?),
        }
    }
    Some((id, skills))
}

/// Handles the dual-job change confirm (0x22D0).
pub fn on_dual_change_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let Some((id, ids)) = decode_confirm(p) else { return Ok(()) };
    // security: ignored unless the dual-job window is open in change mode (a view-only window cannot change the job);
    // an unknown job id is dropped before any change.
    if !flags(w, sid).is_some_and(|f| f.change_dual_job && f.dual_job_can_change) || !gd().econ.dual_job.skills.contains_key(&id) {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    pc.dual_job_id = id;
    let info = pc.player_dual_job_list.entry(id).or_insert(PlayerDualJobInfo {
        dual_job_id: id,
        dual_job_level: 1,
        dual_job_exp: 0,
    });
    if info.dual_job_level == 0 {
        info.dual_job_level = 1;
        info.dual_job_exp = 0;
    }
    // security: the learnable skills are checked against the level of the selected series, so a fresh series cannot
    // learn skills up to another series' level.
    let level = info.dual_job_level;
    let table = gd().econ.dual_job.skills(id);
    let mut skills: Vec<lumeris_db::skill::Skill> = Vec::new();
    for s in ids.into_iter().filter(|&s| s != 0) {
        // security: each skill id counts once
        if skills.iter().any(|x| x.data.id == s) {
            continue;
        }
        // security: a 0 entry (level that does not exist) does not count as learnable
        let ok = table.iter().any(|x| x.dual_job_id == id && u32::from(x.skill_id) == s && x.learn_level.iter().any(|&l| l > 0 && l <= level));
        let Some(sk) = table.iter().find(|x| u32::from(x.skill_id) == s).filter(|_| ok) else { continue };
        let lv = sk.learn_level.iter().filter(|&&l| l > 0 && l <= level).count() as u8;
        // a skill id with no data at that level is skipped.
        if let Some(skill) = gd().skills.get_skill(s, lv) {
            skills.push(skill);
        }
    }
    pc.dual_job_skills = skills;
    pc.dual_job_level = pc.player_dual_job_list.get(&id).map_or(1, |i| i.dual_job_level);
    save_dualjob(w, k);
    send_player_info(w, sid);
    send_skill_list(w, sid);
    (hooks().skill.cast_passive_skills)(w, k);
    if let Some(f) = flags(w, sid) {
        f.change_dual_job = false;
    }
    w.send(sid, pk::dualjob_set_dualjob_info(true, 0));
    Ok(())
}

/// Queues a DB write of every dual-job series, the selected series and its skills.
fn save_dualjob(w: &mut World, k: ActorKey) {
    let Ok(pc) = w.pc(k) else { return };
    let char_id = pc.char_id.0;
    let rows: Vec<DualJobRow> = pc
        .player_dual_job_list
        .values()
        .map(|i| DualJobRow { series: i.dual_job_id, level: i.dual_job_level, exp: i.dual_job_exp })
        .collect();
    let series = pc.dual_job_id;
    let skills: Vec<(u32, u8)> = pc.dual_job_skills.iter().map(|s| (s.data.id, s.level)).collect();
    w.db.push(DbJob::Write {
        name: "save_dualjob",
        run: Box::new(move |db| {
            let (rows, skills) = (rows.clone(), skills.clone());
            Box::pin(async move { db.save_dualjob(char_id, &rows, series, Some(&skills)).await })
        }),
    });
}

fn levels(pc: &ActorPc) -> [u8; 12] {
    std::array::from_fn(|i| pc.player_dual_job_list.get(&(i as u8 + 1)).map_or(0, |d| d.dual_job_level))
}

/// Sends the dual-job levels of all 12 series (called from `pc::info::send_player_info`).
pub fn send_info(w: &mut World, sid: SessionId) {
    let Some(l) = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok()).map(levels) else { return };
    w.send(sid, pk::dualjob_info_send(&l));
}

/// Sends the learned dual-job skills.
pub fn send_skill_list(w: &mut World, sid: SessionId) {
    let Some(pc) = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok()) else { return };
    let s: Vec<(u16, u8)> = pc.dual_job_skills.iter().map(|s| (s.data.id as u16, s.level)).collect();
    w.send(sid, pk::dualjob_skill_send(&s));
}

/// Opens the dual-job window (script command) and sets the window flags; skills are listed only in change mode.
pub fn open_window(w: &mut World, sid: SessionId, can_change: bool) {
    let Some(pc) = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok()) else { return };
    let skills: Vec<u16> = if can_change { pc.dual_job_skills.iter().map(|s| s.data.id as u16).collect() } else { Vec::new() };
    let b = pk::dualjob_window_open(can_change, &levels(pc), u16::from(pc.dual_job_id), &skills);
    w.send(sid, b);
    if let Some(f) = flags(w, sid) {
        f.change_dual_job = true;
        f.dual_job_can_change = can_change;
    }
}
