//! Death exp penalty and the WRP transfer of a PC kill. Called from `damage::apply` at its fixed point in the damage
//! flow.

use lumeris_db::global::PcRace;
use lumeris_db::ids::ActorKey;
use lumeris_db::map::MapFlags;

use super::exp::{LevelType, cast_u64_f32, exp_for_level, sid_of};
use lumeris_db::buff::BuffFlag;
use crate::config::cfg;
use crate::pc::info::{on_flag_map, send_exp, send_player_level};
use crate::social::chat::send_system_text;
use crate::status_calc::required_bonus_point;
use crate::world::World;

/// `(exp(lv + 1) - exp(lv)) * rate`: the u64 difference wraps, then goes through f32.
fn should(lv: u8, ty: LevelType, rate: f32) -> u64 {
    let lv = u32::from(lv);
    cast_u64_f32(exp_for_level(lv + 1, ty).wrapping_sub(exp_for_level(lv, ty)) as f32 * rate)
}

/// The exp loss of a death; on a Dominion map also the level and stat points (none while the Hyper Mana Guardian
/// window runs).
///
/// RNG: dominion level-down only, one `rnd(0, had.len() - 1)` per stat point taken back.
pub fn death_penalty(w: &mut World, pc: ActorKey) {
    let Ok(p) = w.pc(pc) else { return };
    let dominion = on_flag_map(w, p, MapFlags::DOMINION);
    // Hyper Mana Guardian: no Dominion death penalty while its window runs, for every race
    if dominion && crate::timed::boost::MANA_GUARDIAN.is_active(p, chrono::Local::now().naive_local()) {
        return;
    }
    let startup = w.startup.get(&(p.race as u8)).cloned();
    let sid = sid_of(w, pc);
    let c = cfg();
    let Ok(p) = w.pc_mut(pc) else { return };
    if dominion {
        if p.race == PcRace::Dem {
            // intentional: a DEM gets no EXP or level packet
            p.dominion_cexp = p.dominion_cexp.wrapping_sub(cast_u64_f32(p.dominion_cexp as f32 * c.death_penalty_base_dominion));
            p.dominion_jexp = p.dominion_jexp.wrapping_sub(cast_u64_f32(p.dominion_jexp as f32 * c.death_penalty_job_dominion));
            return;
        }
        let (dlv, djlv) = (p.dominion_level(), p.dominion_job_level());
        let should_base = should(dlv, LevelType::CLevel, c.death_penalty_base_dominion);
        let should_job = should(djlv, LevelType::JLevel2, c.death_penalty_job_dominion);
        p.dominion_cexp = p.dominion_cexp.saturating_sub(should_base);
        p.dominion_jexp = p.dominion_jexp.saturating_sub(should_job);
        if p.dominion_cexp < exp_for_level(u32::from(dlv), LevelType::CLevel) {
            let mut should_stats = i32::from(dlv) / 3 + 3;
            while let Ok(p) = w.pc(pc)
                && i32::from(p.dominion_stats_point()) < should_stats
            {
                // a race without a startup row has nothing to take back
                let st = startup.as_ref().map_or([(0, 0); 6], |s| {
                    [(p.str, s.str_), (p.dex, s.dex), (p.int, s.int), (p.vit, s.vit), (p.agi, s.agi), (p.mag, s.mag)]
                });
                let had: Vec<usize> = (0..6).filter(|&i| st[i].0 > st[i].1).collect();
                if had.is_empty() {
                    should_stats = 0;
                    break;
                }
                // intentional: the upper bound is inclusive, so every listed stat can be taken
                let r = w.rnd(0, had.len() as i32 - 1); // stat roll
                let Some(&k) = usize::try_from(r).ok().and_then(|r| had.get(r)) else { break };
                let Ok(p) = w.pc_mut(pc) else { return };
                let s = match k {
                    0 => &mut p.str,
                    1 => &mut p.dex,
                    2 => &mut p.int,
                    3 => &mut p.vit,
                    4 => &mut p.agi,
                    _ => &mut p.mag,
                };
                *s -= 1;
                let add = required_bonus_point(*s);
                p.set_dominion_stats_point(p.dominion_stats_point().wrapping_add(add));
                w.flush_events();
            }
            let Ok(p) = w.pc_mut(pc) else { return };
            p.set_dominion_stats_point(p.dominion_stats_point().wrapping_sub(should_stats as u16));
            w.flush_events();
            let Ok(p) = w.pc_mut(pc) else { return };
            p.set_dominion_level(p.dominion_level().wrapping_sub(1));
            w.flush_events();
        }
        let Ok(p) = w.pc_mut(pc) else { return };
        if p.dominion_jexp < exp_for_level(u32::from(djlv), LevelType::JLevel2) {
            p.set_dominion_job_level(p.dominion_job_level().wrapping_sub(1));
            w.flush_events();
        }
    } else {
        if p.race == PcRace::Dem {
            // intentional: a DEM gets no EXP or level packet
            p.cexp = p.cexp.wrapping_sub(cast_u64_f32(p.cexp as f32 * c.death_penalty_base_emil));
            p.jexp = p.jexp.wrapping_sub(cast_u64_f32(p.jexp as f32 * c.death_penalty_job_emil));
            return;
        }
        let (jlv, jty) = if p.job == p.job_basic() {
            (p.job_level1(), LevelType::JLevel)
        } else if p.job == p.job_2x() {
            (p.job_level2x(), LevelType::JLevel2)
        } else if p.job == p.job_2t() {
            (p.job_level2t(), LevelType::JLevel2)
        } else {
            (p.job_level3(), LevelType::JLevel3)
        };
        let bty = if p.rebirth() { LevelType::CLevel2 } else { LevelType::CLevel };
        let should_job = should(jlv, jty, c.death_penalty_job_emil);
        let should_base = should(p.level(), bty, c.death_penalty_base_emil);
        p.cexp = p.cexp.saturating_sub(should_base);
        p.jexp = p.jexp.saturating_sub(should_job);
        p.cexp = p.cexp.max(exp_for_level(u32::from(p.level()), bty));
        p.jexp = p.jexp.max(exp_for_level(u32::from(jlv), jty));
    }
    if let Some(sid) = sid {
        send_exp(w, sid);
        send_player_level(w, sid);
        if dominion && let Some(t) = crate::l10n::strings().death_penalty {
            send_system_text(w, sid, t);
        }
    }
}

/// Moves WRP from the killed PC `dst` to the killer `src` (or the killer's nearby party).
pub fn process_wrp(w: &mut World, src: ActorKey, dst: ActorKey) {
    let (Ok(s), Ok(d)) = (w.pc(src), w.pc(dst)) else { return };
    // intentional: both levels are the killer's, so the gain is always 5
    let (src_lv, dst_lv) = (i32::from(s.level()), i32::from(s.level()));
    let should = if dst_lv > src_lv { dst_lv - src_lv + 10 } else { 5 };
    let (map, dx, dy) = (d.map_id, i32::from(d.x), i32::from(d.y));
    match s.party_id {
        None => {
            let Ok(s) = w.pc_mut(src) else { return };
            s.set_wrp(s.wrp().wrapping_add(should));
        }
        Some(party) => {
            let members = crate::social::party::members_online(w, party).map_or_else(Vec::new, |m| m.0);
            let valid: Vec<ActorKey> = members
                .into_iter()
                .filter(|&k| {
                    w.pc(k).is_ok_and(|p| {
                        p.online
                            && !p.buff.test(BuffFlag::Dead)
                            && p.map_id == map
                            && (dx - i32::from(p.x)).abs() <= 1200
                            && (dy - i32::from(p.y)).abs() <= 1200
                    })
                })
                .collect();
            // with no valid member the share is skipped, never divided by zero
            if !valid.is_empty() {
                let v = (should / valid.len() as i32).max(1);
                for k in valid {
                    if let Ok(p) = w.pc_mut(k) {
                        p.set_wrp(p.wrp().wrapping_add(v));
                    }
                }
            }
        }
    }
    let lost = should / 2;
    if let Ok(d) = w.pc_mut(dst) {
        d.set_wrp(if d.wrp() > lost { d.wrp() - lost } else { 0 });
    }
    crate::social::wrp::update_ranking(w);
}
