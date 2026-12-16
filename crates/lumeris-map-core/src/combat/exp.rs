//! Experience: base/job exp from kills and quests, level-ups, possession shares, EP and CL.

use lumeris_db::actor::{ActorPc, PlayerMode};
use lumeris_db::data::gd;
use lumeris_db::exp::{EXP_UNKNOWN, PcLevel};
use lumeris_db::global::{PcJob, PcRace};
use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::{ActorId, ActorKey, CharId, PartyId};
use lumeris_db::map::MapFlags;

use crate::combat::calc::{level_diff_reduction, level_spread_factor, party_bonus};
use crate::combat::numcast::cast_u32_f32;
use crate::combat::skill::aid;
use crate::config::cfg;
use crate::events::{EventType, MapEventArgs, SkillArg};
use crate::hooks::hooks;
use crate::ids::SessionId;
use crate::pc::info::{on_flag_map, send_exp, send_player_info};
use crate::session::SessionState;
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::world::broadcast::broadcast;

/// Which exp and level a gain or level-up uses (base, job and their rebirth/joint/dual variants).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LevelType {
    CLevel = 1,
    JLevel = 2,
    JLevel2 = 3,
    JLevel2T = 4,
    CLevel2 = 5,
    JLevel3 = 6,
    DualJ = 7,
}

/// The highest level reachable on track `ty`.
pub fn max_level(ty: LevelType) -> u32 {
    match ty {
        LevelType::CLevel | LevelType::CLevel2 | LevelType::DualJ => 110,
        LevelType::JLevel | LevelType::JLevel2 | LevelType::JLevel3 => 50,
        LevelType::JLevel2T => 0,
    }
}

/// The total exp needed to reach `level` on track `ty`.
pub fn exp_for_level(level: u32, ty: LevelType) -> u64 {
    let f: fn(&PcLevel) -> u64 = match ty {
        LevelType::CLevel => |l| l.cexp,
        LevelType::CLevel2 => |l| l.cexp2,
        LevelType::JLevel => |l| l.jexp,
        LevelType::JLevel2 | LevelType::JLevel2T => |l| l.jexp2,
        LevelType::JLevel3 => |l| l.jexp3,
        LevelType::DualJ => |l| l.dualjexp,
    };
    gd().exp.get(level).map_or(EXP_UNKNOWN, f)
}

/// How many levels `exp` is past `level` on track `ty`, capped at the track's max level. The comparison is strict
/// (`exp >` the next threshold).
pub fn level_delta(level: u32, exp: u64, ty: LevelType) -> u32 {
    let current_max = max_level(ty).saturating_sub(level);
    let mut delta = 0;
    while delta < current_max && exp > exp_for_level(level + delta + 1, ty) {
        delta += 1;
    }
    delta
}

/// The stat points of a base level-up from `level` by `n` (the u16 sum wraps).
pub fn level_up_stat_points(level: u8, n: u8) -> u16 {
    (1..=u16::from(n)).fold(0u16, |acc, i| {
        acc.wrapping_add(((u16::from(level) + i) as f32 / 3.0).ceil() as u16 + 2)
    })
}

pub(crate) fn sid_of(w: &World, pc: ActorKey) -> Option<SessionId> {
    crate::world::actors::current_key(w, pc).and_then(|k| w.session_of(k))
}

fn now() -> chrono::NaiveDateTime {
    chrono::Local::now().naive_local()
}

fn dual_level(pc: &ActorPc) -> Option<u8> {
    (pc.dual_job_id != 0).then(|| pc.player_dual_job_list.get(&pc.dual_job_id).map_or(0, |d| d.dual_job_level))
}

fn add_dual_exp(pc: &mut ActorPc, v: u64) {
    let id = pc.dual_job_id;
    if let Some(d) = pc.player_dual_job_list.get_mut(&id) {
        d.dual_job_exp = d.dual_job_exp.saturating_add(v);
    }
}

/// The job exp kind of the PC's current job, as `check_exp` picks it.
fn job_type(pc: &ActorPc) -> LevelType {
    if pc.dual_job_id != 0 {
        LevelType::DualJ
    } else if pc.job == pc.job_basic() {
        LevelType::JLevel
    } else if pc.job == pc.job_3() {
        LevelType::JLevel3
    } else {
        LevelType::JLevel2
    }
}

/// Most page EXP a PC can hold.
pub const PAGE_EXP_MAX: u64 = 500_000_000_000;

/// Page EXP equals every base EXP gain once the Another Book is unlocked, also past the level cap, up to
/// `PAGE_EXP_MAX`.
pub fn add_page_exp(pc: &mut ActorPc, base: u64) {
    if !crate::pc::actor::another_unlocked(pc) {
        return;
    }
    pc.page_exp = pc.page_exp.saturating_add(base).min(PAGE_EXP_MAX);
}

/// Adds base and job exp, each only while below the exp of its cap level.
fn add_exp(pc: &mut ActorPc, dominion: bool, base: u64, job: u64, dom_job_cap: u32, joint_cap: u32) {
    if dominion {
        if exp_cap_ok(pc.dominion_cexp, 110, LevelType::CLevel) {
            pc.dominion_cexp = pc.dominion_cexp.saturating_add(base);
        }
        if exp_cap_ok(pc.dominion_jexp, dom_job_cap, LevelType::JLevel) {
            pc.dominion_jexp = pc.dominion_jexp.saturating_add(job);
        }
        return;
    }
    add_page_exp(pc, base);
    let bt = if pc.rebirth() { LevelType::CLevel2 } else { LevelType::CLevel };
    if exp_cap_ok(pc.cexp, 110, bt) {
        pc.cexp = pc.cexp.saturating_add(base);
    }
    if pc.job_joint != PcJob::NONE {
        if exp_cap_ok(pc.joint_jexp, joint_cap, LevelType::JLevel2) {
            pc.joint_jexp = pc.joint_jexp.saturating_add(job);
        }
    } else if pc.dual_job_id != 0 {
        add_dual_exp(pc, job);
    } else {
        let jt = job_type(pc);
        if exp_cap_ok(pc.jexp, max_level(jt), jt) {
            pc.jexp = pc.jexp.saturating_add(job);
        }
    }
}

fn exp_cap_ok(exp: u64, cap: u32, ty: LevelType) -> bool {
    exp < exp_for_level(cap, ty)
}

fn get_exp_message(w: &mut World, sid: SessionId, base: u64, job: u64) {
    if (base != 0 || job != 0)
        && let Some(t) = crate::l10n::strings().get_exp
    {
        let text = t.replace("{0}", &(base as u32).to_string()).replace("{1}", &(job as u32).to_string());
        send_system_text(w, sid, &text);
    }
}

fn is_dem(pc: &ActorPc) -> bool {
    pc.race == PcRace::Dem
}

fn check_all(w: &mut World, k: ActorKey) {
    let Ok(pc) = w.pc(k) else { return };
    if is_dem(pc) {
        return;
    }
    let base = if pc.rebirth() { LevelType::CLevel2 } else { LevelType::CLevel };
    let job = job_type(pc);
    check_exp(w, k, base, 1);
    check_exp(w, k, job, 1);
}

/// Quest/script exp: scaled by the quest rate and exp boosts.
pub fn apply_exp(w: &mut World, pc: ActorKey, exp: u64, jexp: u64, pct: f32) {
    let Some(sid) = sid_of(w, pc) else { return };
    let Ok(p) = w.pc(pc) else { return };
    let capped = p.level() >= 110;
    // the partner's share uses the exp before the level cap
    let partner_exp = exp;
    let jexp = if dual_level(p).is_some_and(|l| l >= 110) && p.current_job_level() >= 50 { 0 } else { jexp };
    let gm = w.session(sid).ok().and_then(|s| s.account.as_ref()).map_or(0, |a| i32::from(a.gm_level));
    let t = now();
    let army = crate::content::knight_army::army_bonus(w, p, t).1;
    let pct = pct * cfg().calc_quest_rate(gm, i32::from(p.level()), army);
    let gained = (exp as f32 * pct * crate::timed::ExpBoost::base_factor(p, t)) as u64;
    let real = if capped { 0 } else { gained };
    let realj = (jexp as f32 * pct * crate::timed::ExpBoost::job_factor(p, t)) as u64;
    get_exp_message(w, sid, real, realj);
    let dominion = w.pc(pc).is_ok_and(|p| on_flag_map(w, p, MapFlags::DOMINION));
    // and no player exp boost
    let partner_exp = (partner_exp as f32 * pct) as u64;
    // page EXP keeps coming at the level cap, where the base EXP itself is dropped
    if capped
        && !dominion
        && let Ok(p) = w.pc_mut(pc)
    {
        add_page_exp(p, gained);
    }
    grant_exp(w, pc, dominion, real, realj, partner_exp);
}

/// Adds `real`/`realj` to the PC and `partner_exp` to its summoned partner.
fn grant_exp(w: &mut World, pc: ActorKey, dominion: bool, real: u64, realj: u64, partner_exp: u64) {
    if let Ok(p) = w.pc_mut(pc) {
        // intentional: quest exp caps dominion/joint at 51/50, kill exp at 50/51
        add_exp(p, dominion, real, realj, 51, 50);
    }
    if partner_exp > 0 && w.pc(pc).is_ok_and(|p| p.partner.is_some()) {
        apply_partner_lv_exp(w, pc, partner_exp, true);
    }
    check_all(w, pc);
}

/// `pct` percent of the base exp between the PC's base level and the next one (0 at the cap level).
pub fn base_exp_percent_to_next(pc: &ActorPc, pct: u64) -> u64 {
    let ty = if pc.rebirth() { LevelType::CLevel2 } else { LevelType::CLevel };
    let lv = u32::from(pc.level());
    if lv >= max_level(ty) {
        return 0;
    }
    exp_for_level(lv + 1, ty).saturating_sub(exp_for_level(lv, ty)) * pct / 100
}

/// Fixed base exp from an item: no rate, boost or campaign scaling, always on the normal (non-Dominion) track.
pub fn apply_exp_unscaled(w: &mut World, pc: ActorKey, exp: u64) {
    let Some(sid) = sid_of(w, pc) else { return };
    if exp == 0 || w.pc(pc).is_ok_and(|p| p.level() >= 110) {
        return;
    }
    get_exp_message(w, sid, exp, 0);
    grant_exp(w, pc, false, exp, 0, exp);
}

/// Kill exp. The bond bonus looks the master up by char id.
pub fn apply_kill_exp(w: &mut World, pc: ActorKey, mob_base: u32, mob_job: u32, mob_level: u8, pct: f32) {
    let Some(sid) = sid_of(w, pc) else { return };
    let mut pct = if pct < 0.0 { 1.0 } else { pct };
    let recycle = crate::timed::RecycleWorldBuff::factor(&w.server_vars, now());
    let army = crate::content::knight_army::army_bonus_of(w, pc, now()).0;
    pct *= cfg().calc_exp_rate(recycle, army);
    pct = apply_bond_bonus(w, pc, mob_base, mob_level, pct);
    let Ok(p) = w.pc(pc) else { return };
    if crate::content::dungeon::is_private_dungeon(w, p.map_id) {
        pct *= crate::content::dungeon::PRIVATE_EXP_FACTOR;
    }
    if crate::timed::NetCafe::is_active(p, now()) {
        pct += 0.5;
    }
    let base = (mob_base as f32 * pct) as u64;
    let job = (mob_job as f32 * pct) as u64;
    let t = now();
    let kb = (base as f32 * crate::timed::ExpBoost::base_factor(p, t)) as u64;
    let kj = (job as f32 * crate::timed::ExpBoost::job_factor(p, t)) as u64;
    let msg_b = if p.level() >= 110 { 0 } else { kb };
    let msg_j = if dual_level(p).is_some() && p.current_job_level() >= 50 { 0 } else { kj };
    get_exp_message(w, sid, msg_b, msg_j);
    let dominion = w.pc(pc).is_ok_and(|p| on_flag_map(w, p, MapFlags::DOMINION));
    possession_share(w, pc, dominion, (base, job), (mob_base, mob_job), pct);
    if let Ok(p) = w.pc_mut(pc) {
        // intentional: kill-exp caps (50/51) differ from the quest path
        add_exp(p, dominion, kb, kj, 50, 51);
    }
    if w.session(sid).is_ok_and(|s| s.state != SessionState::Disconnected) {
        send_exp(w, sid);
    }
    check_all(w, pc);
}

/// f32 to u64 by truncation; the values here are non-negative and below 2^63, where the saturating `as`
/// truncates exactly.
pub(crate) fn cast_u64_f32(x: f32) -> u64 {
    x as u64
}

/// `if v >= lim { v = lim - 1 }`, wrapping when `lim` is 0.
fn cap_below(v: &mut u64, lim: u64) {
    if *v >= lim {
        *v = lim.wrapping_sub(1);
    }
}

/// The exp factor of a possessor; `d` = possessor - host level.
pub fn possession_factor(d: i32) -> f32 {
    match d {
        101.. => 0.6,
        91.. => 0.5,
        61.. => 0.4,
        31.. => 0.3,
        -30.. => 0.1,
        -60.. => 0.005,
        -90.. => 0.001,
        -99.. => 0.0001,
        _ => 0.00001,
    }
}

/// The possessors' share of a kill. `base`/`job` are the unboosted kill exp; `mob_*` feed the possession-exp
/// numbers. The adds wrap.
fn possession_share(
    w: &mut World,
    killer: ActorKey,
    dominion: bool,
    (base, job): (u64, u64),
    (mob_base, mob_job): (u32, u32),
    pct: f32,
) {
    let Ok(k) = w.pc(killer) else { return };
    let (host_lv, host_rebirth, host_dem) = (i32::from(k.level()), k.rebirth(), is_dem(k));
    let dom_c_lim = exp_for_level(51, LevelType::CLevel);
    let j2_lim = exp_for_level(50, LevelType::JLevel2);
    for i in crate::world::actors::possessed_actors(w, killer) {
        if i == killer {
            continue;
        }
        let Ok(p) = w.pc_mut(i) else { continue };
        let f = possession_factor(i32::from(p.level()) - host_lv);
        let (fb, fj) = (cast_u64_f32(base as f32 * f), cast_u64_f32(job as f32 * f));
        let joint = p.job_joint != PcJob::NONE;
        if dominion {
            p.dominion_cexp = p.dominion_cexp.wrapping_add(cast_u64_f32(base as f32 * 0.1));
            cap_below(&mut p.dominion_cexp, dom_c_lim);
        } else if !p.rebirth() {
            if p.cexp < exp_for_level(110, LevelType::CLevel) {
                p.cexp = p.cexp.wrapping_add(fb);
            }
        } else if p.cexp < exp_for_level(110, LevelType::CLevel2) {
            p.cexp = p.cexp.wrapping_add(fb);
        }
        if !dominion {
            add_page_exp(p, fb);
        }
        if joint {
            p.joint_jexp = p.joint_jexp.wrapping_add(fj);
            cap_below(&mut p.joint_jexp, j2_lim);
            if p.dual_job_id != 0 {
                add_dual_exp(p, fj);
            }
        } else if dominion {
            // intentional: the dominion job share goes to the killer, the cap is checked on the possessor
            if let Ok(kp) = w.pc_mut(killer) {
                kp.dominion_jexp = kp.dominion_jexp.wrapping_add(cast_u64_f32(job as f32 * 0.1));
            }
            let Ok(p) = w.pc_mut(i) else { continue };
            cap_below(&mut p.dominion_jexp, j2_lim);
        } else if p.dual_job_id != 0 {
            add_dual_exp(p, fj);
        } else {
            let ty = if p.job == p.job_basic() {
                LevelType::JLevel
            } else if !p.rebirth() {
                LevelType::JLevel2
            } else {
                LevelType::JLevel3
            };
            if p.jexp < exp_for_level(50, ty) {
                p.jexp = p.jexp.wrapping_add(fj);
            }
        }
        let Ok(p) = w.pc(i) else { continue };
        let job_ty = if joint || dominion {
            LevelType::JLevel2
        } else if p.dual_job_id != 0 {
            LevelType::DualJ
        } else if p.job == p.job_basic() {
            LevelType::JLevel
        } else if !p.rebirth() {
            LevelType::JLevel2
        } else {
            LevelType::JLevel3
        };
        if !host_dem {
            // intentional: the killer's rebirth flag picks the possessor's base type
            check_exp(w, i, if host_rebirth { LevelType::CLevel2 } else { LevelType::CLevel }, 1);
            check_exp(w, i, job_ty, 1);
        }
        let Some(sid) = sid_of(w, i) else { continue };
        if w.session(sid).is_ok_and(|s| s.state != SessionState::Disconnected) {
            send_exp(w, sid);
            if (mob_base != 0 || mob_job != 0)
                && let Some(t) = crate::l10n::strings().possession_exp
            {
                // intentional: the job number shown has no `pct`
                let b = cast_u32_f32(mob_base as f32 * pct * f);
                let j = cast_u32_f32(mob_job as f32 * f);
                send_system_text(w, sid, &t.replace("{0}", &b.to_string()).replace("{1}", &j.to_string()));
            }
        }
    }
}

/// The bond (master/pupil) bonus: the master gains achievement and teaching points, the kill exp rises by 20%.
fn apply_bond_bonus(w: &mut World, pc: ActorKey, mob_base: u32, mob_level: u8, pct: f32) -> f32 {
    let Ok(p) = w.pc(pc) else { return pct };
    if p.master == 0 {
        return pct;
    }
    let (lv, map) = (p.level(), p.map_id);
    let Some(&m) = w.pc_by_char.get(&CharId(p.master)) else { return pct };
    if w.pc(m).map_or(true, |mp| !mp.online || mp.map_id != map) {
        return pct;
    }
    let diff = i32::from(mob_level) - i32::from(lv);
    if diff > 0 {
        let achievement = (diff as f32 * 3.5).floor() as i32;
        if achievement > 0
            && let Ok(mp) = w.pc_mut(m)
        {
            mp.bond_achievement_point = mp.bond_achievement_point.saturating_add(achievement);
            let tier = if mp.rebirth() || mp.job_level3() > 0 { 1.5 } else { 0.75 };
            let gained = mob_base as f32 * pct * 1.2;
            let instruction = ((gained / f32::from(lv.max(1)) * tier).floor() as i32).min(300);
            if instruction > 0 {
                mp.bond_teaching_point = mp.bond_teaching_point.saturating_add(instruction);
            }
            // the pupil limit and the bond-point packet are left to the bond module
        }
    }
    pct * 1.2
}

/// Hands out the kill exp of a dead mob from the damage table of its AI state.
pub fn process_mob_exp(w: &mut World, mob: ActorKey) {
    let Some(a) = w.resolve(mob) else { return };
    let Some(m) = a.actor.as_mob() else { return };
    if m.owner.is_some() || crate::content::daily_dungeon::is_daily_dungeon_map(w, a.actor.map_id) {
        return;
    }
    // exp comes from the mob's base data
    let Some(d) = m.base_data.as_deref() else { return };
    let (base_exp, job_exp, mob_level, mob_id, race) = (d.base_exp, d.job_exp, d.level, m.mob_id(), d.race);
    let (max_hp, map_id, mx, my) = (a.actor.max_hp.max(1), a.actor.map_id, a.actor.x, a.actor.y);
    let Some(st) = (hooks().ai.state)(w, mob) else { return };
    if st.master.is_some_and(|k| w.resolve(k).is_some_and(|x| x.actor.as_mob().is_some())) {
        return;
    }
    let mut table: Vec<(ActorId, i32)> = st.damage_table.iter().map(|(&id, &d)| (id, d)).collect();
    let last_attacker = st.last_attacker;
    let pc_of = |w: &World, id: ActorId| w.maps.get(&map_id).and_then(|m| m.get_actor(id)).filter(|&k| w.pc(k).is_ok_and(|p| p.online));
    let dead = |p: &ActorPc| p.buff.test(BuffFlag::Dead);
    // while `partner_trail_active`, a partner's damage counts for its owner (capped at max HP)
    for i in 0..table.len() {
        let Some(owner) = w.maps.get(&map_id).and_then(|m| m.get_actor(table[i].0)).and_then(|k| crate::partner::partner_ref(w, k)).and_then(|p| p.owner) else {
            continue;
        };
        if !crate::partner::managers::partner_trail_active(w, owner) {
            continue;
        }
        let Some(oid) = w.resolve(owner).map(|a| a.actor.actor_id) else { continue };
        let dmg = std::mem::replace(&mut table[i].1, 0);
        match table.iter_mut().find(|e| e.0 == oid) {
            Some(e) => e.1 = e.1.saturating_add(dmg).min(max_hp as i32),
            None => table.push((oid, dmg.min(max_hp as i32))),
        }
    }
    let rate = cfg().calc_exp_rate(crate::timed::RecycleWorldBuff::factor(&w.server_vars, now()), 1.0);
    let trust = super::partner_exp::mob_trust_value(u32::from(mob_level));
    let has_partner = |w: &World, k: ActorKey| {
        w.pc(k).is_ok_and(|p| p.partner.is_some() && p.inventory.equipment(lumeris_db::item::EquipSlot::Pet).is_some())
    };
    let mut trusted: Vec<ActorKey> = Vec::new();
    // solo rows first in table order, then each party in first-appearance order
    let mut parties: Vec<(PartyId, i64)> = Vec::new();
    for &(id, dmg) in &table {
        let Some(k) = pc_of(w, id) else { continue };
        process_monster_guide(w, k, mob_id);
        let Ok(p) = w.pc(k) else { continue };
        match p.party_id {
            None => {
                if !dead(p) {
                    let diff = (i32::from(p.level()) - i32::from(mob_level)).abs();
                    let share = dmg as f32 / max_hp as f32 * level_diff_reduction(diff);
                    apply_kill_exp(w, k, base_exp, job_exp, mob_level, share);
                }
                if has_partner(w, k) && w.pc(k).is_ok_and(|p| !dead(p)) {
                    let pexp = (base_exp as f32 * (rate * (dmg as f32 / max_hp as f32))) as u64;
                    apply_partner_lv_exp(w, k, pexp, false);
                    apply_partner_reliability_exp(w, k, trust, false, race);
                    trusted.push(k);
                    let name = w.pc(k).ok().and_then(|p| p.partner).and_then(|q| crate::partner::partner_ref(w, q)).map(|a| a.name.clone());
                    if let (Some(sid), Some(name)) = (sid_of(w, k), name) {
                        send_system_text(w, sid, &format!("Partner {name} gained {} EXP and {trust} trust", pexp / 10));
                    }
                }
            }
            Some(party) => {
                let i = parties.iter().position(|&(q, _)| q == party).unwrap_or_else(|| {
                    parties.push((party, 0));
                    parties.len() - 1
                });
                // the running sum is capped at max HP after every add
                parties[i].1 = (parties[i].1 + i64::from(dmg)).min(i64::from(max_hp));
            }
        }
    }
    for (party, party_dmg) in parties {
        let members: Vec<ActorKey> = crate::social::party::members_online(w, party)
            .map_or_else(Vec::new, |m| m.0)
            .into_iter()
            .filter(|&q| {
                w.pc(q).is_ok_and(|p| {
                    p.online
                        && !dead(p)
                        && p.map_id == map_id
                        && (i32::from(p.x) - i32::from(mx)).abs() <= 1200
                        && (i32::from(p.y) - i32::from(my)).abs() <= 1200
                })
            })
            .collect();
        if members.is_empty() {
            continue;
        }
        let levels: Vec<i32> = members.iter().filter_map(|&q| w.pc(q).ok()).map(|p| i32::from(p.level())).collect();
        let total: i32 = levels.iter().sum::<i32>().max(1);
        let spread = levels.iter().max().unwrap_or(&0) - levels.iter().min().unwrap_or(&0);
        let bonus = (party_bonus(members.len()) * party_dmg.max(0) as f32 / max_hp as f32).max(0.0) * level_spread_factor(spread);
        for (q, lv) in members.into_iter().zip(levels) {
            let diff = (lv - i32::from(mob_level)).abs();
            apply_kill_exp(w, q, base_exp, job_exp, mob_level, bonus * level_diff_reduction(diff) * lv as f32 / total as f32);
            if has_partner(w, q) {
                let pexp = (base_exp as f32 * (rate * bonus * (lv as f32 / total as f32))) as u64;
                apply_partner_lv_exp(w, q, pexp, true);
                if last_attacker == Some(q) {
                    apply_partner_reliability_exp(w, q, trust, true, race);
                    trusted.push(q);
                }
            }
        }
    }
    // a killing blow by a summoned partner earns its owner's partner the trust even when the owner did not fight
    let owner = last_attacker
        .and_then(|k| crate::partner::partner_ref(w, k).and_then(|a| a.owner).map(|o| (k, o)))
        .filter(|&(k, o)| w.pc(o).is_ok_and(|p| p.online && !dead(p) && p.partner == Some(k)) && has_partner(w, o))
        .map(|(_, o)| o);
    if let Some(o) = owner
        && !trusted.contains(&o)
    {
        apply_partner_reliability_exp(w, o, trust, true, race);
    }
}

/// Records a first kill of `mob_id` in the monster guide.
fn process_monster_guide(w: &mut World, pc: ActorKey, mob_id: u32) {
    let Ok(p) = w.pc_mut(pc) else { return };
    if p.monster_guide.get(&mob_id) == Some(&true) {
        return;
    }
    p.monster_guide.insert(mob_id, true);
    let char_id = p.char_id;
    w.db.push(crate::db_writer::DbJob::Write {
        name: "save_mob_guide",
        run: Box::new(move |db| Box::pin(async move { db.save_mob_guide(char_id.0, mob_id, true).await })),
    });
    if let Some(sid) = sid_of(w, pc) {
        crate::quest::mob_search::on_new_monster_discover(w, sid, mob_id);
    }
}

pub use super::partner_exp::{apply_partner_food_exp, apply_partner_lv_exp, apply_partner_reliability_exp};

/// Tamaire exp: raw exp, no rate or boost.
pub fn apply_tamaire_exp(w: &mut World, pc: ActorKey, cexp: u32, jexp: u32) {
    let Some(sid) = sid_of(w, pc) else { return };
    let Ok(p) = w.pc_mut(pc) else { return };
    let (c, j) = (u64::from(cexp), u64::from(jexp));
    add_page_exp(p, c);
    if !p.rebirth() {
        if exp_cap_ok(p.cexp, 110, LevelType::CLevel) {
            p.cexp = p.cexp.saturating_add(c);
        }
        let jt = if p.job == p.job_basic() { LevelType::JLevel } else { LevelType::JLevel2 };
        if exp_cap_ok(p.jexp, 50, jt) {
            p.jexp = p.jexp.saturating_add(j);
        }
    } else {
        if exp_cap_ok(p.cexp, 110, LevelType::CLevel2) {
            p.cexp = p.cexp.saturating_add(c);
        }
        if exp_cap_ok(p.jexp, 50, LevelType::JLevel3) {
            p.jexp = p.jexp.saturating_add(j);
        }
        add_dual_exp(p, j);
    }
    use crate::packets::pc::{EXP_MESSAGE_TAMAIRE, exp_message};
    w.send(sid, exp_message(i64::from(cexp), i64::from(jexp), 0, EXP_MESSAGE_TAMAIRE));
    if w.session(sid).is_ok_and(|s| s.state != SessionState::Disconnected) {
        send_exp(w, sid);
    }
    check_all(w, pc);
}

/// Sends a level-up for track `ty` when the PC's exp is past the next level.
pub fn check_exp(w: &mut World, pc: ActorKey, ty: LevelType, when: u8) {
    let Some(sid) = sid_of(w, pc) else { return };
    let want = if when == 1 { SessionState::Loaded } else { SessionState::Loading };
    if w.session(sid).map_or(true, |s| s.state != want) {
        return;
    }
    let Ok(p) = w.pc(pc) else { return };
    let (level, exp, send_ty) = match ty {
        LevelType::CLevel | LevelType::CLevel2 => (p.level(), p.cexp, ty),
        LevelType::JLevel => (p.job_level1(), p.jexp, ty),
        LevelType::JLevel2 | LevelType::JLevel2T => {
            if p.job_joint != PcJob::NONE {
                (p.joint_job_level(), p.joint_jexp, LevelType::JLevel2)
            } else if p.job == p.job_2t() {
                (p.job_level2t(), p.jexp, LevelType::JLevel2T)
            } else {
                (p.job_level2x(), p.jexp, LevelType::JLevel2)
            }
        }
        LevelType::JLevel3 if p.job_level3() < 50 => (p.job_level3(), p.jexp, ty),
        LevelType::DualJ => match p.player_dual_job_list.get(&p.dual_job_id) {
            Some(d) if p.dual_job_id != 0 && d.dual_job_level < 110 => (d.dual_job_level, d.dual_job_exp, ty),
            _ => return,
        },
        _ => return,
    };
    let lookup = if send_ty == LevelType::JLevel2T { LevelType::JLevel2 } else { send_ty };
    let delta = level_delta(u32::from(level), exp, lookup);
    if delta > 0 {
        send_level_up(w, pc, send_ty, delta.min(255) as u8);
    }
}

/// Applies `n` levels on track `ty`. Each hooked setter is followed by `flush_events`, so the setter reactions
/// (level packet, `calc_status` + `send_player_info`) reach the client before 0x023F.
// intentional: the joint job never levels from exp and level-up repeats on every `check_exp`
pub fn send_level_up(w: &mut World, pc: ActorKey, ty: LevelType, n: u8) {
    let Some(sid) = sid_of(w, pc) else { return };
    let Ok(p) = w.pc_mut(pc) else { return };
    let dem = p.race == PcRace::Dem;
    let mut lvtype = 0u8;
    match ty {
        LevelType::CLevel | LevelType::CLevel2 => {
            if p.level() < 110 {
                if !dem {
                    let add = level_up_stat_points(p.level(), n);
                    p.set_stats_point(p.stats_point().wrapping_add(add));
                    w.flush_events();
                }
                let Ok(p) = w.pc_mut(pc) else { return };
                p.set_level(p.level().wrapping_add(n));
                w.flush_events();
                lvtype = 1;
            }
        }
        _ => {
            if !dem && p.job_joint == PcJob::NONE {
                let n16 = u16::from(n);
                match ty {
                    LevelType::JLevel => {
                        p.set_job_level1(p.job_level1().wrapping_add(n));
                        p.set_skill_point(p.skill_point().wrapping_add(n16));
                        w.flush_events();
                    }
                    LevelType::JLevel2 => {
                        p.set_job_level2x(p.job_level2x().wrapping_add(n));
                        p.set_skill_point2x(p.skill_point2x().wrapping_add(n16));
                        w.flush_events();
                    }
                    LevelType::JLevel2T => {
                        p.set_job_level2t(p.job_level2t().wrapping_add(n));
                        p.set_skill_point2t(p.skill_point2t().wrapping_add(n16));
                        w.flush_events();
                    }
                    LevelType::JLevel3 => {
                        p.set_job_level3(p.job_level3().wrapping_add(n));
                        p.set_skill_point3(p.skill_point3().wrapping_add(n16));
                        w.flush_events();
                    }
                    _ => {
                        let id = p.dual_job_id;
                        if let Some(d) = p.player_dual_job_list.get_mut(&id)
                            && d.dual_job_level < 110
                        {
                            d.dual_job_level = d.dual_job_level.wrapping_add(n);
                        }
                    }
                }
            }
            lvtype = 2;
        }
    }
    let arg = MapEventArgs::Skill(Box::new(SkillArg { x: lvtype, s_actor: aid(w, pc), ..Default::default() }));
    broadcast(w, EventType::LevelUp, Some(&arg), pc, true);
    crate::status_calc::calc_status(w, pc);
    if let Ok(p) = w.pc_mut(pc) {
        p.hp = p.max_hp;
        p.mp = p.max_mp;
        p.sp = p.max_sp;
    }
    broadcast(w, EventType::HpmpspUpdate, None, pc, false);
    send_player_info(w, sid);
    crate::social::ring::send_ring_member(w, sid);
    crate::social::party::send_party_info(w, sid);
    // the partner's level-difference decay reads the owner's level
    if lvtype == 1
        && let Some(k) = crate::partner::summoned(w, pc)
    {
        crate::partner::calc(w, k);
        crate::partner::basic_detail(w, sid);
    }
}

/// (CL threshold, EP needed) per row.
#[rustfmt::skip]
const CL_TABLE: [(i16, i16); 54] = [
    (0, 1), (82, 3), (96, 4), (124, 5), (152, 6), (163, 11), (177, 12), (192, 13), (207, 14), (223, 15), (238, 16),
    (243, 23), (248, 24), (258, 25), (269, 26), (279, 27), (289, 28), (300, 29), (310, 30), (320, 31), (320, 31),
    (325, 41), (332, 42), (340, 43), (347, 44), (355, 45), (363, 46), (371, 47), (380, 48), (388, 49), (395, 50),
    (402, 51), (406, 63), (409, 64), (415, 65), (422, 66), (427, 67), (433, 68), (440, 69), (446, 70), (448, 90),
    (452, 91), (457, 92), (461, 93), (465, 94), (468, 95), (475, 96), (474, 97), (477, 98), (480, 99), (484, 100),
    (486, 500), (30000, 70), (30000, 70),
];

/// The Dominion-map table: (CL threshold, EP needed) per row.
#[rustfmt::skip]
const CL_TABLE_DOM: [(i16, i16); 53] = [
    (0, 1), (82, 3), (96, 4), (124, 5), (152, 6), (163, 11), (177, 12), (192, 13), (207, 14), (223, 15), (238, 16),
    (244, 23), (248, 24), (258, 25), (269, 26), (279, 27), (289, 28), (300, 29), (310, 30), (320, 31), (325, 41),
    (332, 42), (340, 43), (347, 44), (355, 45), (363, 46), (371, 47), (380, 48), (388, 49), (395, 50), (402, 51),
    (406, 63), (409, 64), (415, 65), (422, 66), (427, 67), (433, 68), (440, 69), (446, 70), (448, 90), (452, 91),
    (457, 92), (461, 93), (465, 94), (468, 95), (475, 96), (474, 97), (477, 98), (480, 99), (484, 100), (486, 500),
    (30000, 6), (30000, 6),
];

/// The EP needed at `cl`: `cl < 0` → the first row, `cl >= 30000` → the last row.
pub fn ep_required(cl: i16, dominion: bool) -> i16 {
    let t: &[(i16, i16)] = if dominion { &CL_TABLE_DOM } else { &CL_TABLE };
    match t.iter().position(|&(th, _)| cl < th) {
        Some(0) => t[0].1,
        Some(i) => t[i - 1].1,
        None => t[t.len() - 1].1,
    }
}

/// Adds EP; a DEM gains a CL per filled EP row and, off Dominion maps, the base level that its CL implies.
pub fn apply_ep(w: &mut World, pc: ActorKey, ep: i32) {
    let Ok(p) = w.pc(pc) else { return };
    let dominion = on_flag_map(w, p, MapFlags::DOMINION);
    let Ok(p) = w.pc_mut(pc) else { return };
    let mut count = ep;
    let mut cl: i32 = 0;
    while count > 0 {
        let (base_cl, used) = if dominion { (p.dominion_cl, &mut p.dominion_ep_used) } else { (p.cl, &mut p.ep_used) };
        let max_ep = i32::from(ep_required((i32::from(base_cl) + cl) as i16, dominion));
        if i32::from(*used) + count >= max_ep {
            cl += 1;
            // at least 1 per level, so a corrupt `used >= max_ep` cannot grow `count` and loop forever
            count -= (max_ep - i32::from(*used)).max(1);
            *used = 0;
        } else {
            *used = (i32::from(*used) + count) as i16;
            count = 0;
        }
    }
    // security: on a Dominion map the EP is priced in Dominion CL, so it raises the Dominion CL, never the normal
    // CL (which would cost about 1 EP per CL).
    if cl > 0 && p.race == PcRace::Dem && dominion {
        p.dominion_cl = p.dominion_cl.saturating_add(cl as i16);
    } else if cl > 0 && p.race == PcRace::Dem {
        p.cl = p.cl.saturating_add(cl as i16);
        let should = ((i32::from(p.cl) - 9) / 4 + 1) as u8;
        if should > p.level() {
            let n = should - p.level();
            send_level_up(w, pc, LevelType::CLevel, n);
        }
    }
}

/// Whether a death costs exp in this player mode.
pub fn death_penalty_applies(mode: PlayerMode) -> bool {
    !matches!(mode, PlayerMode::ColiseumMode | PlayerMode::KnightWar)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ep_table_edges() {
        assert_eq!(ep_required(0, false), 1);
        assert_eq!(ep_required(243, false), 23);
        assert_eq!(ep_required(243, true), 16);
        assert_eq!(ep_required(-1, false), 1);
        assert_eq!(ep_required(30000, false), 70);
        assert_eq!(ep_required(30000, true), 6);
    }

    /// Page EXP follows each base EXP gain, also when base EXP is capped, up to its own cap; dominion EXP adds none.
    #[test]
    fn page_exp_follows_base_exp() {
        crate::testkit::install_fixture();
        let mut pc = ActorPc::new();
        add_exp(&mut pc, false, 500, 7, 50, 51);
        assert_eq!(pc.page_exp, 0, "nothing before the unlock");
        crate::pc::actor::unlock_another(&mut pc);
        pc.cexp = u64::MAX;
        add_exp(&mut pc, false, 500, 7, 50, 51);
        assert_eq!((pc.page_exp, pc.cexp), (500, u64::MAX));
        add_exp(&mut pc, true, 300, 0, 50, 51);
        assert_eq!(pc.page_exp, 500);
        add_exp(&mut pc, false, u64::MAX, 0, 50, 51);
        assert_eq!(pc.page_exp, PAGE_EXP_MAX);
    }
}
