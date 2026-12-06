//! Job-change hooks: the 2-1/2-2 job switch window and reply, and the stat-point reset.

use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_db::status::total_bonus_point_for_stats;
use lumeris_db::actor::ActorPc;
use lumeris_lib::Packet;
use tokio::sync::oneshot;

use super::info;
use crate::events::{EffectArg, EventType, MapEventArgs};
use crate::ids::SessionId;
use crate::script::ctx::{ScriptCtx, ScriptError};
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::{HErr, HResult};

/// Returns every spent stat point and resets the six stats to the race's starting values.
pub fn reset_status_point(w: &mut World, pc: ActorKey) {
    let Ok(p) = w.pc(pc) else { return };
    // An unknown race has no starting values; the reset is a no-op.
    let Some(s) = w.startup.get(&(p.race as u8)).cloned() else {
        return;
    };
    let Ok(p) = w.pc_mut(pc) else { return };
    let start = [s.str_, s.dex, s.int, s.vit, s.agi, s.mag];
    let cur = [p.str, p.dex, p.int, p.vit, p.agi, p.mag];
    // Each step goes through the hooked setter, so the client receives six LEVEL packets.
    for i in 0..6 {
        let v = p.stats_point().wrapping_add(total_bonus_point_for_stats(start[i], cur[i]));
        p.set_stats_point(v);
    }
    [p.str, p.dex, p.int, p.vit, p.agi, p.mag] = start;
    crate::status_calc::calc_status(w, pc);
    if let Some(sid) = w.session_of(pc) {
        info::send_player_info(w, sid);
    }
}

/// Parses c-npc-job-switch: `(unknown, item_use_count, skills)`.
pub fn parse_npc_job_switch(p: &mut Packet) -> Result<(i32, u32, Vec<u16>), HErr> {
    let unknown = p.get_i32_at(2)?;
    let count = p.get_u32_at(6)?;
    let n = p.get_u8_at(10)?;
    let skills = (0..usize::from(n)).map(|i| p.get_u16_at(11 + 2 * i)).collect::<Result<_, _>>()?;
    Ok((unknown, count, skills))
}


/// Handles the c-npc-job-switch packet (0x02BE), the reply to the job switch window.
pub fn on_npc_job_switch(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (unknown, use_count, skills) = parse_npc_job_switch(p)?;
    let k = w.session_pc(sid)?;
    let Some((reply, required)) = w.session_mut(sid)?.player.npc_job_switch.take() else {
        return Ok(());
    };
    // security: the waiting script is gone (its book/item take never runs), so no switch happens.
    if reply.is_closed() {
        return Ok(());
    }
    // security: the script's required item is checked and taken in this same step, so dropping it while the 0x02BC
    // window is open cannot give a free switch.
    if let Some(id) = required {
        let reduce = crate::config::cfg().job_switch_reduce_item;
        let need = if id == reduce { use_count.checked_add(1) } else { Some(1) };
        if need.is_none_or(|n| crate::item::count_item(w, k, id) < n) {
            let _ = reply.send(false);
            return Ok(());
        }
    }
    let res = unknown != 0 && switch_job(w, k, use_count, &skills)?;
    if res && let Some(id) = required {
        crate::item::delete_item_id(w, k, id, 1, true);
    }
    // Every outcome resolves the waiting script (too few items resolves to false), so it never waits forever.
    let _ = reply.send(res);
    Ok(())
}

/// The s-npc-job-switch fields of the 2-1 <-> 2-2 job switch window.
fn job_switch_window(pc: &ActorPc, reduce_item: u32) -> Vec<u8> {
    let (mut job, mut level, mut reduced, mut reserve, mut max) = (pc.job, 0u8, 0u8, 0u16, 0u8);
    if pc.job == pc.job_2x() {
        let jl = pc.job_level2t();
        (job, level, reduced, reserve, max) = (pc.job_2t(), jl, jl - jl / 5, u16::from(pc.job_level2x() / 10), jl / 5);
    } else if pc.job == pc.job_2t() {
        let jl = pc.job_level2x();
        (job, level, reduced, reserve, max) = (pc.job_2x(), jl, jl - jl / 5, u16::from(pc.job_level2t() / 10), jl / 5);
    }
    let count = pc.inventory.get_item_by(reduce_item, SearchType::ItemId).map_or(0, |i| u32::from(i.stack.min(max.into())));
    // The skill id is sent as u16.
    let skills: Vec<(u16, u8)> = pc.skills2.values().map(|s| (s.id() as u16, s.level)).collect();
    crate::packets::quest::job_switch(job.0, reduced, level, reduce_item, count, reserve, &skills)
}

impl ScriptCtx {
    /// Opens the job switch window (0x02BC), then waits for the c-npc-job-switch packet (0x02BE).
    /// `required_item` (one of it) is checked and taken by the reply handler in the same step as the switch; the
    /// script must not take it again.
    pub async fn job_switch(&mut self, required_item: Option<u32>) -> Result<bool, ScriptError> {
        let rx = self.with(|w, h| {
            let sid = h.sid.ok_or_else(|| ScriptError::Msg("a required object is missing.".into()))?;
            let p = job_switch_window(w.pc(h.pc).map_err(|_| ScriptError::PcGone)?, crate::config::cfg().job_switch_reduce_item);
            w.send(sid, p);
            let (tx, rx) = oneshot::channel();
            w.session_mut(sid).map_err(|_| ScriptError::PcGone)?.player.npc_job_switch = Some((tx, required_item));
            Ok(rx)
        })??;
        rx.await.map_err(|_| ScriptError::PcGone)
    }
}

/// Performs the switch when the client confirms; false when the item stack is too small.
fn switch_job(w: &mut World, k: ActorKey, use_count: u32, skills: &[u16]) -> Result<bool, HErr> {
    let pc = w.pc(k)?;
    let item = pc.inventory.get_item_by(crate::config::cfg().job_switch_reduce_item, SearchType::ItemId).map(|i| (i.slot, i.stack));
    // intentional (client-visible): a use count without any reduce item reports success without a switch.
    if item.is_none() && use_count != 0 {
        return Ok(true);
    }
    if let Some((slot, stack)) = item {
        if u32::from(stack) < use_count {
            return Ok(false);
        }
        crate::item::delete_item(w, k, slot, use_count as u16, true);
    }
    let pc = w.pc_mut(k)?;
    pc.skills_reserve.clear();
    let to_2t = pc.job == pc.job_2x();
    let count = if to_2t {
        usize::from(pc.job_level2x() / 10)
    } else if pc.job == pc.job_2t() {
        usize::from(pc.job_level2t() / 10)
    } else {
        0
    };
    if count >= skills.len() {
        for &s in skills {
            if let Some(sk) = pc.skills2.get(&u32::from(s)).cloned() {
                pc.skills_reserve.insert(u32::from(s), sk);
            }
        }
    }
    (crate::hooks::hooks().skill.reset_skill)(w, k, 2);
    let pc = w.pc_mut(k)?;
    let jl = if to_2t { pc.job_level2t() } else { pc.job_level2x() };
    let lost = (i64::from(jl / 5) - i64::from(use_count)).max(0) as i32;
    let exp_col: fn(&lumeris_db::exp::PcLevel) -> u64 = |l| l.jexp2;
    if to_2t {
        pc.job = pc.job_2t();
        let sp = pc.skill_point2t();
        pc.set_skill_point2t(if i32::from(sp) > lost { sp - lost as u16 } else { 0 });
        pc.set_job_level2t(jl.wrapping_sub(lost as u8));
        w.flush_events();
    } else {
        pc.job = pc.job_2x();
        let sp = pc.skill_point2x();
        pc.set_skill_point2x(if i32::from(sp) > lost { sp - lost as u16 } else { 0 });
        pc.set_job_level2x(jl.wrapping_sub(lost as u8));
        w.flush_events();
    }
    let pc = w.pc_mut(k)?;
    let new_lv = if to_2t { pc.job_level2t() } else { pc.job_level2x() };
    pc.jexp = gd().exp.get(u32::from(new_lv)).map_or(lumeris_db::exp::EXP_UNKNOWN, exp_col);
    let actor_id = pc.actor_id.0;
    crate::status_calc::calc_status(w, k);
    if let Some(sid) = w.session_of(k) {
        info::send_player_info(w, sid);
    }
    let arg = MapEventArgs::Effect(EffectArg { effect_id: 4131, actor_id, ..Default::default() });
    broadcast(w, EventType::ShowEffect, Some(&arg), k, true);
    Ok(true)
}
