//! Skill handlers, normal attack, cast pipeline and damage entry points.

use lumeris_db::actor::{Actor, ActorPc, PlayerMode};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{Element, JobType, MotionType, PcJob};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_db::map::MapFlags;
use lumeris_db::persist::{CharSave, SaveScope};
use lumeris_db::skill::{Skill, skill_flags};
use lumeris_lib::Packet;
use tokio::time::{Duration, Instant};

use crate::combat::numcast::{cast_i32_u32, cast_u16, cast_u16_f32, cast_u16_f64, cast_u32, cast_u32_f32};
use crate::combat::{additions, damage, flag, skill_util};
use crate::db_writer::DbJob;
use crate::events::{EventType, MapEventArgs, SkillArg, SkillArgType};
use crate::hooks::hooks;
use crate::ids::{SessionId, TaskId};
use crate::packets::combat as pk;
use crate::pc::info::{on_flag_map, send_actor_hpmpsp, send_hack, send_player_info};
use crate::sched::MapTask;
use crate::session::SessionState;
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::world::actors::current_key;
use crate::world::broadcast::{broadcast, send_effect};
use crate::{HErr, HResult};

const AUTO_ATTACK: &str = "AutoAttack";
const SKILL_CAST: &str = "SkillCast";
const RANGE_ATTACK: &str = "RangeAttack";
/// The EnergyExcess MP surcharge by its `t_int["EnergyExcess"]` level.
const ENERGY_EXCESS: [f32; 6] = [0.0, 0.05, 0.16, 0.28, 0.4, 0.65];
/// The EaseCt cast-time cut by `ease_ct_lv`.
const EASE_CT: [f32; 6] = [0.0, 0.5, 0.7, 0.8, 0.9, 1.0];

/// The wire id of a live actor (0 when gone).
pub(crate) fn aid(w: &World, k: ActorKey) -> u32 {
    current_key(w, k).map_or(0, |k| k.id.0)
}

fn sid_of(w: &World, k: ActorKey) -> Option<SessionId> {
    current_key(w, k).and_then(|k| w.session_of(k))
}

fn save_char(w: &mut World, k: ActorKey) {
    let Ok(pc) = w.pc(k) else { return };
    let save = CharSave::capture(pc, SaveScope { item_info: true, full_info: true }, &gd().maps);
    w.db.push(DbJob::SaveChar(Box::new(save), None));
}

fn skill_event(arg: &SkillArg) -> MapEventArgs {
    MapEventArgs::Skill(Box::new(arg.clone()))
}

// ---- skill tree ----

/// Skill tree of the PC's job (1 basic, 2 expert, 3 technical, 4 third); 0 = none.
fn tree_type(pc: &ActorPc, id: u32) -> u8 {
    let has = |job: PcJob| gd().skills.skill_list(job).iter().any(|&(i, _)| i == id);
    if has(pc.job_basic()) {
        1
    } else if has(pc.job_2x()) {
        2
    } else if has(pc.job_2t()) {
        3
    } else if has(pc.job_3()) {
        4
    } else {
        0
    }
}

fn tree_job(pc: &ActorPc, ty: u8) -> PcJob {
    match ty {
        1 => pc.job_basic(),
        2 => pc.job_2x(),
        3 => pc.job_2t(),
        _ => pc.job_3(),
    }
}

fn points(pc: &ActorPc, ty: u8) -> u16 {
    match ty {
        1 => pc.skill_point(),
        2 => pc.skill_point2x(),
        3 => pc.skill_point2t(),
        _ => pc.skill_point3(),
    }
}

fn set_points(pc: &mut ActorPc, ty: u8, v: u16) {
    match ty {
        1 => pc.set_skill_point(v),
        2 => pc.set_skill_point2x(v),
        3 => pc.set_skill_point2t(v),
        _ => pc.set_skill_point3(v),
    }
}

fn job_level_of(pc: &ActorPc, ty: u8) -> u8 {
    match ty {
        1 => pc.job_level1(),
        2 => pc.job_level2x(),
        3 => pc.job_level2t(),
        _ => pc.job_level3(),
    }
}

fn dict_has(pc: &ActorPc, ty: u8, id: u32) -> Option<u8> {
    let d = match ty {
        1 => &pc.skills,
        2 | 3 => &pc.skills2,
        _ => &pc.skills3,
    };
    d.get(&id).map(|s| s.level)
}

fn dict_put(pc: &mut ActorPc, ty: u8, s: Skill) {
    let id = s.id();
    match ty {
        1 => {
            pc.skills.insert(id, s);
        }
        2 => {
            pc.skills2_1.insert(id, s.clone());
            pc.skills2.insert(id, s);
        }
        3 => {
            pc.skills2_2.insert(id, s.clone());
            pc.skills2.insert(id, s);
        }
        _ => {
            pc.skills3.insert(id, s);
        }
    }
}

/// The reply, list refresh and save after a level-up or learn request.
fn after_tree_change(w: &mut World, sid: SessionId, k: ActorKey, reply: Vec<u8>, changed: bool) {
    w.send(sid, reply);
    send_skill_list(w, sid);
    (hooks().skill.cast_passive_skills)(w, k);
    send_player_info(w, sid);
    // security: only a successful change saves, so a flood of failing requests queues no saves.
    if changed {
        save_char(w, k);
    }
}

/// Handles c-skill-level-up (0x022B).
pub fn on_skill_lv_up(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = u32::from(pk::parse_u16_at2(&p.data)?);
    let k = w.session_pc(sid)?;
    let pc = w.pc(k)?;
    let ty = tree_type(pc, id);
    let mut result: i8 = -1;
    let mut reply_id = 0u16;
    if ty != 0 {
        match dict_has(pc, ty, id) {
            None => result = -4,
            Some(level) => {
                let cur = gd().skills.get_skill(id, level);
                // the skill data's `job_lv` gates the level-up; a skill without one (0) always passes
                if cur.as_ref().is_some_and(|s| job_level_of(pc, ty) < s.job_lv) {
                    let lv = cur.map_or(0, |s| s.job_lv);
                    send_system_text(w, sid, &format!("{} 未达到技能升级等级！需求等级：{lv}", pc.name));
                    return Ok(());
                }
                let max_lv = cur.as_ref().map_or(0, |s| s.data.max_lv);
                if points(pc, ty) < 1 {
                    result = -2;
                } else if max_lv == 6 && level == 5 {
                    send_system_text(w, sid, "无法直接领悟这项技能的精髓。");
                    return Ok(());
                } else if level >= max_lv {
                    // security: `>=` also refuses a level above the data max
                    result = -5;
                } else if let Some(next) = gd().skills.get_skill(id, level + 1) {
                    let pc = w.pc_mut(k)?;
                    let left = points(pc, ty) - 1;
                    set_points(pc, ty, left);
                    dict_put(pc, ty, next);
                    w.flush_events();
                    result = 0;
                    reply_id = id as u16;
                } else {
                    result = -5;
                }
            }
        }
    }
    let pc = w.pc(k)?;
    let (sp2, job) = if pc.job == pc.job_2x() {
        (pc.skill_point2x(), 1)
    } else if pc.job == pc.job_2t() {
        (pc.skill_point2t(), 2)
    } else if pc.job == pc.job_3() {
        (pc.skill_point3(), 3)
    } else {
        (0, 0)
    };
    let reply = pk::skill_level_up(reply_id, pc.skill_point(), sp2, job, result as u8);
    after_tree_change(w, sid, k, reply, result == 0);
    Ok(())
}

/// Handles c-skill-learn (0x0227).
pub fn on_skill_learn(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = u32::from(pk::parse_u16_at2(&p.data)?);
    let k = w.session_pc(sid)?;
    let pc = w.pc(k)?;
    let ty = tree_type(pc, id);
    let (reply, learned) = 'r: {
        if ty == 0 {
            break 'r (pk::skill_learn(0, 0, 0, -1i8 as u8), false);
        }
        let job_lv = gd().skills.skill_list(tree_job(pc, ty)).iter().find(|&&(i, _)| i == id).map_or(0, |&(_, l)| l);
        if dict_has(pc, ty, id).is_some() {
            // intentional: an already learned skill answers -4 (the not-learned code)
            break 'r (pk::skill_learn(0, 0, 0, -4i8 as u8), false);
        }
        if points(pc, ty) < 3 {
            break 'r (pk::skill_learn(0, 0, 0, -2i8 as u8), false);
        }
        let Some(skill) = gd().skills.get_skill(id, 1) else {
            break 'r (pk::skill_learn(0, 0, 0, -1i8 as u8), false);
        };
        if job_level_of(pc, ty) < job_lv {
            break 'r (pk::skill_learn(0, 0, 0, -3i8 as u8), false);
        }
        let pc = w.pc_mut(k)?;
        let left = points(pc, ty) - 3;
        set_points(pc, ty, left);
        dict_put(pc, ty, skill);
        w.flush_events();
        let pc = w.pc(k)?;
        let sp2 = match ty {
            1 if pc.job == pc.job_2x() => pc.skill_point2x(),
            1 if pc.job == pc.job_2t() => pc.skill_point2t(),
            1 => 0,
            2 => pc.skill_point2x(),
            3 => pc.skill_point2t(),
            _ => pc.skill_point3(),
        };
        (pk::skill_learn(id as u16, pc.skill_point(), sp2, 0), true)
    };
    after_tree_change(w, sid, k, reply, learned);
    Ok(())
}

// ---- skill list ----

/// The job level sent in the skill list: the level the PC's current job lists for `id`, else 1; not the tree's job.
fn job_lv_for(pc: &ActorPc, id: u32) -> u8 {
    gd().skills.skill_list(pc.job).iter().find(|&&(i, _)| i == id).map_or(1, |&(_, l)| l)
}

fn list_packet(pc: &ActorPc, tree: Option<PcJob>, learned: &lumeris_db::actor::SlotDict<u32, Skill>, job: u8) -> Vec<u8> {
    let mut list: Vec<pk::ListEntry> = Vec::new();
    if let Some(t) = tree {
        for &(id, _) in gd().skills.skill_list(t) {
            if !learned.contains_key(&id) && gd().skills.get_skill(id, 0).is_some() {
                list.push(pk::ListEntry { id, level: 0, job_lv: job_lv_for(pc, id) });
            }
        }
    }
    for s in learned.values() {
        list.push(pk::ListEntry { id: s.id(), level: s.level, job_lv: job_lv_for(pc, s.id()) });
    }
    pk::skill_list(&list, job)
}

/// The H.E.ART skills of a job line: the two every character has, then the line's own. Race and gender do not
/// matter. The client keeps at most 5 ids and drops a longer list whole.
pub fn heart_skills(job: JobType) -> &'static [u16] {
    match job {
        JobType::Fighter => &[10100, 10102, 10103, 10104],
        JobType::SpellUser => &[10100, 10102, 10105, 10106],
        JobType::BackPacker => &[10100, 10102, 10107, 10109],
        JobType::Novice | JobType::None => &[10100, 10102, 10101],
    }
}

/// Sends the H.E.ART skill list of the PC's job line.
pub fn send_heart_skill_list(w: &mut World, sid: SessionId) {
    let Ok(k) = w.session_pc(sid) else { return };
    let Ok(pc) = w.pc(k) else { return };
    let p = pk::heart_skill_list(heart_skills(pc.job_type()));
    w.send(sid, p);
}

/// Sends the skill lists of every tree, the reserve list and the joint list.
pub fn send_skill_list(w: &mut World, sid: SessionId) {
    let Ok(k) = w.session_pc(sid) else { return };
    let Ok(pc) = w.pc(k) else { return };
    let dominion = on_flag_map(w, pc, MapFlags::DOMINION);
    let tree = |j: PcJob| (!dominion).then_some(j);
    let mut out = vec![list_packet(pc, tree(pc.job_basic()), &pc.skills, 0)];
    if pc.rebirth() || pc.job == pc.job_3() {
        out.push(list_packet(pc, tree(pc.job_2x()), &pc.skills2_1, 1));
        out.push(list_packet(pc, tree(pc.job_2t()), &pc.skills2_2, 2));
        out.push(list_packet(pc, tree(pc.job_3()), &pc.skills3, 3));
    } else {
        if pc.job == pc.job_2x() {
            out.push(list_packet(pc, tree(pc.job_2x()), &pc.skills2, 1));
        } else if pc.job == pc.job_2t() {
            out.push(list_packet(pc, tree(pc.job_2t()), &pc.skills2, 2));
        }
        // no Dominion reserve-skill switch: the reserve list is always sent
        let reserve: Vec<(u32, u8)> = pc.skills_reserve.values().map(|s| (s.id(), s.level)).collect();
        out.push(pk::reserve_list(&reserve));
    }
    let joint: Vec<u32> = if pc.job_joint != PcJob::NONE {
        gd().skills
            .skill_list(pc.job_joint)
            .iter()
            .filter(|&&(_, l)| l <= pc.joint_job_level())
            .map(|&(i, _)| i)
            .collect()
    } else {
        Vec::new()
    };
    out.push(pk::joint_list(&joint));
    for p in out {
        w.send(sid, p);
    }
}

// ---- battle status ----

/// Ends regeneration and a non-dead motion, then broadcasts the battle status change.
pub fn send_change_status(w: &mut World, k: ActorKey) {
    w.remove_task(k, "Regeneration");
    if let Ok(pc) = w.pc_mut(k)
        && pc.motion != MotionType::NONE
        && pc.motion != MotionType::DEAD
    {
        pc.motion = MotionType::NONE;
        pc.motion_loop = false;
    }
    broadcast(w, EventType::ChangeStatus, None, k, true);
}

fn stop_auto_attack(w: &mut World, k: ActorKey) {
    if let Ok(pc) = w.pc_mut(k) {
        pc.auto_attack = false;
    }
    w.remove_task(k, AUTO_ATTACK);
}

/// Handles c-skill-change-battle-status (0x0FA5).
pub fn on_skill_change_battle_status(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let status = pk::parse_u8_at2(&p.data)?;
    let k = w.session_pc(sid)?;
    if status == 0 {
        stop_auto_attack(w, k);
    }
    if w.pc(k)?.battle_status != status {
        w.pc_mut(k)?.battle_status = status;
        send_change_status(w, k);
    }
    if status == 0 && w.remove_task(k, RANGE_ATTACK) {
        w.pc_mut(k)?.t_int["RangeAttackMark"] = 0;
    }
    let pc = w.pc(k)?;
    let has_task = w.actor_rt(k)?.tasks.contains_key(SKILL_CAST);
    let caster = (pc.skills.contains_key(&14000) || pc.skills3.contains_key(&14000))
        && (pc.job == PcJob::CARDINAL || pc.job == PcJob::ASTRALIST);
    if has_task && status == 0 && caster {
        hpmpsp(w, k);
        // intentional: result 20 is sent without cancelling the cast
        w.send(sid, pk::cast_result(0, 20, k.id.0, 0, 0, 0, 0, 0));
    }
    Ok(())
}

// ---- ranged charge ----

/// The ranged charge task (due 500 ms, period 500 ms).
struct RangeAttack {
    pc: ActorKey,
    count: u32,
}

impl MapTask for RangeAttack {
    fn name(&self) -> &str {
        "RangeAttack"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let Some(k) = current_key(w, self.pc) else {
            w.deactivate_task(me);
            return Ok(());
        };
        let pc = w.pc(k)?;
        if pc.mp as f32 >= pc.max_mp as f32 * 0.33 {
            self.count += 1;
        }
        let bloom = pc.t_int["BloomCount"];
        let full = pc.status.playman > 0 && pc.mp == pc.max_mp && pc.job == PcJob::HAWKEYE;
        // intentional: count stays 1 while MP is low, so effect 4230 repeats every 500 ms
        if self.count == 1 {
            w.pc_mut(k)?.t_int["RangeAttackMark"] = 1;
            show_effect_on_actor(w, k, 4230);
        } else if self.count == 3 && (bloom >= 5 || full) {
            w.pc_mut(k)?.t_int["RangeAttackMark"] = 2;
            show_effect_on_actor(w, k, 4163);
            w.deactivate_task(me);
        } else if self.count == 5 && bloom >= 5 {
        } else if self.count >= 5 {
            w.deactivate_task(me);
        }
        Ok(())
    }
}

/// Handles c-skill-range-attack (0x0FAA).
pub fn on_skill_range_attack(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let actor = pk::parse_u32_at2(&p.data)?;
    let k = w.session_pc(sid)?;
    let speed = if additions::has(w, k, "FreeFire") { 0 } else { 410 };
    w.send(sid, pk::range_attack(actor, speed));
    let now = chrono::Local::now().naive_local();
    let pc = w.pc_mut(k)?;
    pc.t_time["RangedCharge"] = now;
    pc.t_int["RangeAttackMark"] = 0;
    w.remove_task(k, RANGE_ATTACK);
    w.add_task(k, RANGE_ATTACK, Box::new(RangeAttack { pc: k, count: 0 }), 500, 500);
    Ok(())
}

// ---- normal attack ----

/// The AutoAttack one-shot task: the next swing of the auto-attack loop.
struct AutoAttack {
    pc: ActorKey,
    sid: SessionId,
}

impl MapTask for AutoAttack {
    fn name(&self) -> &str {
        AUTO_ATTACK
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        w.deactivate_task(me);
        let Some(k) = current_key(w, self.pc) else { return Ok(()) };
        if let Ok(rt) = w.actor_rt_mut(k)
            && rt.tasks.get(AUTO_ATTACK) == Some(&me)
        {
            rt.tasks.remove(AUTO_ATTACK);
        }
        let target = w.session(self.sid)?.combat.last_attack_packet.unwrap_or(0);
        let r = skill_attack(w, self.sid, target, true);
        if let Ok(pc) = w.pc_mut(k) {
            pc.t_int["AttackDetect"] = 0;
        }
        r
    }
}

fn fail_attack(w: &mut World, k: ActorKey) {
    let mut arg = SkillArg { s_actor: aid(w, k), attack_type: 0xFF, affected_actors: vec![k], ..Default::default() };
    arg.init();
    broadcast(w, EventType::Attack, Some(&skill_event(&arg)), k, true);
    stop_auto_attack(w, k);
}

/// The swing delay: two separate truncations, then the skill aspd percentage.
fn swing_delay(aspd: i16, rate: f32, perc: f32) -> i32 {
    let mut delay = (2000f32 * (1.0 - f32::from(aspd) / 1000.0)) as i32;
    delay = (delay as f32 * rate) as i32;
    if perc >= 1.0 {
        delay = (delay as f32 / perc) as i32;
    }
    delay
}

/// security: only valid targets can be hit; without this check a client could name any actor id (a PC in town, a
/// partner, a golem, itself). Non-mob targets must pass the PvP rules below; every mob stays attackable (symbol mobs
/// included). Dead targets pass here and get the fail packet later; an invisible target (nobody can see it,
/// `visibility::sees`) is refused.
fn valid_attack_target(w: &World, s: ActorKey, d: ActorKey) -> bool {
    let (Ok(pc), Some(da)) = (w.pc(s), w.resolve(d)) else { return false };
    if da.actor.actor_id == pc.actor_id || da.actor.invisible {
        return false;
    }
    let knight = |m: PlayerMode| {
        matches!(
            m,
            PlayerMode::KnightEast
                | PlayerMode::KnightWest
                | PlayerMode::KnightSouth
                | PlayerMode::KnightNorth
                | PlayerMode::KnightFlower
                | PlayerMode::KnightRock
        )
    };
    let arena = |a: PlayerMode, b: PlayerMode| {
        a == b && matches!(a, PlayerMode::ColiseumMode | PlayerMode::Wrp | PlayerMode::KnightWar)
    };
    let pet_owner_ok = |owner: Option<ActorKey>| {
        owner.and_then(|o| w.pc(o).ok()).is_some_and(|o| arena(pc.mode(), o.mode()) && pc.party_id != o.party_id)
    };
    match &da.actor {
        Actor::Mob(_) => true,
        Actor::Shadow(sh) if sh.another => true,
        Actor::Pc(t) => {
            let (a, b) = (pc.mode(), t.mode());
            // security: opposing knights fight even in one party, so enemy drill teams cannot join one party through a
            // Normal-mode member and become immune to each other
            let enemy_knights = knight(a) && knight(b);
            t.online
                && (arena(a, b) || enemy_knights)
                && !(knight(a) && a == b)
                && (enemy_knights || !(pc.party_id.is_some() && pc.party_id == t.party_id))
                && t.possession_target == 0
        }
        Actor::Pet(p) => pet_owner_ok(p.owner_pc),
        Actor::Shadow(sh) => pet_owner_ok(sh.base.owner_pc),
        _ => false,
    }
}

/// Handles c-skill-attack (0x0F9F).
pub fn on_skill_attack(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let target = pk::parse_skill_attack(&p.data)?;
    skill_attack(w, sid, target, false)
}

/// A normal attack on `target`; `auto` is a swing of the auto-attack loop.
fn skill_attack(w: &mut World, sid: SessionId, target: u32, auto: bool) -> HResult {
    let k = w.session_pc(sid)?;
    let pc = w.pc(k)?;
    if !pc.online || pc.hp == 0 {
        return Ok(());
    }
    let map_id = pc.map_id;
    // security: the target is looked up on the attacker's own map only
    let Some(d) = w.maps.get(&map_id).and_then(|m| m.get_actor(ActorId(target))) else { return Ok(()) };
    let Some(da) = w.resolve(d) else { return Ok(()) };
    if da.actor.map_id != map_id {
        return Ok(());
    }
    if !valid_attack_target(w, k, d) {
        // the out-of-reach answer; it also ends an auto-attack loop whose target stopped being valid
        fail_attack(w, k);
        return Ok(());
    }
    let (d_is_mob, d_hp, d_dead, dx, dy) =
        (matches!(&da.actor, Actor::Mob(m) if !m.another), da.actor.hp, da.actor.buff.test(BuffFlag::Dead), da.actor.x, da.actor.y);
    let pc = w.pc_mut(k)?;
    if pc.t_int["targetID"] != target as i32 {
        pc.t_int["targetID"] = target as i32;
        if d_is_mob && d_hp > 0 {
            pc.partner_target = Some(d);
        }
    }
    if !auto && pc.auto_attack {
        pc.t_int["AttackDetect"] += 1;
        let n = pc.t_int["AttackDetect"];
        let name = pc.name.clone();
        if n >= 3 {
            let v = w.server_vars.ints.entry(format!("{name}AttackDetect")).or_insert(0);
            *v = v.saturating_add(n);
        }
        w.session_mut(sid)?.combat.last_attack_packet = Some(target);
        return Ok(());
    }
    if auto && !pc.auto_attack {
        return Ok(());
    }
    let reach = (i32::from(pc.x) - i32::from(dx)).abs() / 100;
    let reach = reach.max((i32::from(pc.y) - i32::from(dy)).abs() / 100);
    if (pc.range as i64 + 1) < i64::from(reach) {
        fail_attack(w, k);
        return Ok(());
    }
    pc.last_attack_actor_id = ActorId(0);
    for n in ["Meditatioon", "Hiding", "fish", "IAmTree", "Cloaking", "Invisible"] {
        additions::end_and_remove(w, k, n);
    }
    if ["Stun", "Sleep", "Frozen", "Stone"].iter().any(|n| additions::has(w, k, n)) {
        return Ok(());
    }
    let now = Instant::now();
    if now < w.session(sid)?.combat.attack_stamp {
        fail_attack(w, k);
        return Ok(());
    }
    if d_hp == 0 || d_dead {
        fail_attack(w, k);
        return Ok(());
    }
    let mut arg = SkillArg::default();
    let st = &w.pc(k)?.status;
    let (aspd, perc) = (st.aspd, st.aspd_skill_perc);
    let delay = swing_delay(aspd, arg.delay_rate, perc);
    if w.pc(k)?.hp > 0 {
        attack(w, k, d, &mut arg, 1.0);
    }
    if !arg.affected_actors.is_empty() {
        w.session_mut(sid)?.combat.attack_stamp = now + Duration::from_millis(delay.max(0) as u64);
    }
    let Some(k) = current_key(w, k) else { return Ok(()) };
    broadcast(w, EventType::Attack, Some(&skill_event(&arg)), k, true);
    if let Some(partner) = w.pc(k)?.partner {
        crate::partner::partner_on_master_attack(w, partner, d);
    }
    crate::partner::partner_talking(w, sid, crate::partner::TalkEvent::BATTLE, 1, 20000);
    w.session_mut(sid)?.combat.last_attack_packet = Some(target);
    let pc = w.pc_mut(k)?;
    pc.last_attack_actor_id = ActorId(target);
    let delay = swing_delay(pc.status.aspd, arg.delay_rate, pc.status.aspd_skill_perc);
    pc.auto_attack = true;
    w.session_mut(sid)?.combat.auto_attack_delay_ms = delay;
    w.remove_task(k, AUTO_ATTACK);
    w.add_task(k, AUTO_ATTACK, Box::new(AutoAttack { pc: k, sid }), if delay <= 0 { 60 } else { delay }, 0);
    Ok(())
}

// ---- damage entry points ----

/// The hits of one normal attack: 2 with a dual gun or claw, else 1; a combo roll replaces it with `combo_skill`.
fn combo_count(w: &mut World, s: ActorKey) -> u8 {
    let Ok(pc) = w.pc(s) else { return 1 };
    let dual = pc.inventory.equipment(EquipSlot::RightHand).is_some_and(|i| {
        matches!(i.base_data(&gd().items.items).item_type, ItemType::DUALGUN | ItemType::CLAW)
    });
    let (rate, skill) = (i32::from(pc.status.combo_rate_skill), pc.status.combo_skill);
    let mut combo = if dual { 2 } else { 1 };
    if w.rnd(0, 99) < rate {
        combo = skill as u8;
    }
    combo
}

/// A normal attack from `s` on `d` at `factor`, with its combo hits.
pub fn attack(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, factor: f32) {
    if !check_status_can_be_attacked(w, s, 1) {
        if let Some(sid) = sid_of(w, s) {
            send_system_text(w, sid, "Cannot act state.");
        }
        return;
    }
    let combo = combo_count(w, s);
    arg.s_actor = aid(w, s);
    arg.d_actor = aid(w, d);
    arg.affected_actors = vec![d; usize::from(combo)];
    arg.attack_type = w.resolve(s).map_or(0, |a| a.actor.status.attack_type as u8);
    arg.delay_rate = 1.0 + f32::from(combo) / 2.0;
    let targets = arg.affected_actors.clone();
    damage::physical_attack_2(w, s, &targets, arg, Element::Neutral, factor);
}

pub(crate) fn possession_host(w: &World, s: ActorKey) -> Option<ActorKey> {
    let pc = w.pc(s).ok()?;
    if pc.possession_target == 0 {
        return None;
    }
    w.maps.get(&pc.map_id)?.get_actor(ActorId(pc.possession_target))
}

/// Cancels a running cast: the SKILL_CANCEL broadcast is sent even when ≤ 200 ms remain.
pub fn cancel_skill_cast(w: &mut World, a: ActorKey) {
    let Some(&task) = w.actor_rt(a).ok().and_then(|rt| rt.tasks.get(SKILL_CAST)) else { return };
    if w.resolve(a).is_some_and(|x| x.actor.t_int["CanNotInterrupted"] == 1) {
        return;
    }
    let sid = sid_of(w, a);
    if w.task_next(task).is_some_and(|d| d.saturating_duration_since(Instant::now()) > Duration::from_millis(200)) {
        w.remove_task(a, SKILL_CAST);
        if let Some(s) = sid.and_then(|s| w.session_mut(s).ok()) {
            s.combat.pending_cast = None;
        }
        // the autocast chain waiting for this cast ends as an abort does
        crate::combat::autocast::cancel(w, a);
    }
    broadcast(w, EventType::SkillCancel, None, a, true);
}

/// Shows effect `effect` on actor `a`.
pub fn show_effect_on_actor(w: &mut World, a: ActorKey, effect: u32) {
    send_effect(w, a, effect);
}

/// Whether the mob type name contains "boss", case-insensitive.
pub fn is_boss_mob(mob_type: &str) -> bool {
    mob_type.to_ascii_lowercase().contains("boss")
}

/// Whether `a` may act: no stun-like status, and for `kind` 0 and 2 also no Silence/SkillForbid; other kinds pass.
pub fn check_status_can_be_attacked(w: &World, a: ActorKey, kind: u8) -> bool {
    let base = ["Confused", "Frozen", "Stone", "Stun", "Sleep", "Paralyse"];
    let extra: &[&str] = match kind {
        1 => &[],
        0 | 2 => &["Silence", "SkillForbid"],
        _ => return true,
    };
    !base.iter().chain(extra).any(|n| additions::has(w, a, n))
}

/// Queues `skill_id` as the PC's next combo skill.
pub fn set_next_combo_skill(w: &mut World, pc: ActorKey, skill_id: u32) {
    if let Some(s) = sid_of(w, pc).and_then(|s| w.session_mut(s).ok()) {
        s.combat.next_combo.push(skill_id);
    }
}

// ---- cast pipeline ----

/// Whether the PC knows skill `id` at level `lv` or higher in any of its skill lists.
fn check_skill(pc: &ActorPc, id: u32, lv: u8) -> bool {
    let has = |d: &lumeris_db::actor::SlotDict<u32, Skill>| d.get(&id).is_some_and(|s| s.level >= lv);
    has(&pc.skills)
        || has(&pc.skills2)
        || has(&pc.skills2_1)
        || has(&pc.skills2_2)
        || has(&pc.skills3)
        || has(&pc.skills_reserve)
        || (pc.dual_job_id != 0 && pc.dual_job_skills.iter().any(|s| s.id() == id && s.level >= lv))
        // security: H.E.ART skills are level 1 and only those of the PC's own job line
        || (lv <= 1 && heart_skills(pc.job_type()).iter().any(|&h| u32::from(h) == id))
        // security: joint skills are granted at level 1 (the 0x022F list), never at a higher requested level
        || (pc.job_joint != PcJob::NONE
            && lv <= 1
            && gd().skills.skill_list(pc.job_joint).iter().any(|&(i, l)| i == id && l <= pc.joint_job_level()))
}

/// Element Bless 3107-3112: ATTACK-flagged support buffs cast on the caster and on allies.
const SUPPORT_ATTACK: std::ops::RangeInclusive<u32> = 3107..=3112;
/// Support skills aimed at dead actors: Resurrection 3055 (also cast by the revive items), Vicariously Resu 3251 and
/// the partner resurrections 6817, 15168, 15172, 15391.
const REVIVE: [u32; 6] = [3055, 3251, 6817, 15168, 15172, 15391];
/// Offensive skills without the ATTACK flag: TurnUndead 3078 (a magic attack on the target).
const OFFENSIVE_NO_ATTACK: [u32; 1] = [3078];

/// security: target checks for a cast; without them a client could aim any attack skill at any actor id. An offensive
/// skill (ATTACK flag except `SUPPORT_ATTACK`, plus `OFFENSIVE_NO_ATTACK`) aimed at an actor (data target 2, or a
/// ground skill, target 4, that names an actor other than the caster, since the skill may still hit that actor) needs
/// a live actor on the caster's map within the skill range (or the weapon range, if longer) plus one tile (-11),
/// which `valid_attack_target` accepts (-14); target id 0xFFFFFFFF is refused for it (-11). 0 = ok. Support and self
/// skills, and target id 0xFFFFFFFF on anything else, are not checked here. A support skill (data target 2) aimed at another actor needs a visible actor on the caster's map in
/// the same reach (-11), and a live one unless the skill is in `REVIVE` (-11). Without that, Healing (holy damage on
/// undead) could hit any mob on the map, invisible ones included, and a heal or buff could land on a dead actor.
fn cast_target_err(w: &World, k: ActorKey, skill: &Skill, d_actor: u32) -> i32 {
    let id = skill.id();
    let offensive = if skill.attack() { !SUPPORT_ATTACK.contains(&id) } else { OFFENSIVE_NO_ATTACK.contains(&id) };
    let t = skill.data.target;
    if !(t == 2 || t == 4) || (!offensive && t == 4) {
        return 0;
    }
    // no target: the skill would land on the caster, so a single-target attack needs one
    if d_actor == 0xFFFF_FFFF {
        return if offensive && t == 2 { -11 } else { 0 };
    }
    let Ok(pc) = w.pc(k) else { return -11 };
    // a ground skill aimed at the caster is a plain ground cast; the skill gets the caster as its target
    if d_actor == pc.actor_id.0 && (t == 4 || !offensive) {
        return 0;
    }
    let Some(d) = w.maps.get(&pc.map_id).and_then(|m| m.get_actor(ActorId(d_actor))) else { return -11 };
    let Some(da) = w.resolve(d) else { return -11 };
    let a = &da.actor;
    if a.map_id != pc.map_id {
        return -11;
    }
    let dead = a.hp == 0 || a.buff.test(BuffFlag::Dead);
    if !offensive {
        if a.invisible || (dead && !REVIVE.contains(&id)) {
            return -11;
        }
    } else if dead {
        return -11;
    } else if !valid_attack_target(w, k, d) {
        return -14;
    }
    let reach = ((i32::from(pc.x) - i32::from(a.x)).abs() / 100).max((i32::from(pc.y) - i32::from(a.y)).abs() / 100);
    if skill.data.range < 0 || i64::from(reach) <= i64::from(skill.data.range).max(i64::from(pc.range)) + 1 { 0 } else { -11 }
}

/// security: the cast cell of a ground skill (data target 4) is checked, so a client cannot place it anywhere on the
/// map. The cell must lie on the map and within the skill range (or the weapon range, if longer) plus two tiles of
/// the caster (the 16→8 bit cell rounding); range -1 is unlimited. Movement skills also need a walkable cell
/// (`kit::area::walk_cell` in the skill crate).
fn ground_cell_ok(w: &World, k: ActorKey, skill: &Skill, x: u8, y: u8) -> bool {
    if skill.data.target != 4 {
        return true;
    }
    let Ok(pc) = w.pc(k) else { return false };
    let Some(info) = w.maps.get(&pc.map_id).map(|m| m.info) else { return false };
    if u16::from(x) >= info.width || u16::from(y) >= info.height {
        return false;
    }
    if skill.data.range < 0 {
        return true;
    }
    let (px, py) = (lumeris_db::global::pos_x16to8(pc.x, info.width), lumeris_db::global::pos_y16to8(pc.y, info.height));
    let reach = (i32::from(px) - i32::from(x)).abs().max((i32::from(py) - i32::from(y)).abs());
    i64::from(reach) <= i64::from(skill.data.range).max(i64::from(pc.range)) + 2
}

/// The SkillCast one-shot task: completes the pending cast when the cast time ends.
struct SkillCastTask {
    pc: ActorKey,
    sid: SessionId,
}

impl MapTask for SkillCastTask {
    fn name(&self) -> &str {
        SKILL_CAST
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        w.deactivate_task(me);
        if let Some(k) = current_key(w, self.pc)
            && let Ok(rt) = w.actor_rt_mut(k)
            && rt.tasks.get(SKILL_CAST) == Some(&me)
        {
            rt.tasks.remove(SKILL_CAST);
        }
        let Some(arg) = w.session_mut(self.sid)?.combat.pending_cast.take() else { return Ok(()) };
        on_skill_cast_complete(w, self.sid, *arg);
        Ok(())
    }
}

/// Handles c-skill-cast (0x1387).
pub fn on_skill_cast(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let c = pk::parse_skill_cast(&p.data)?;
    // security: a dead PC cannot cast (`skill_attack` refuses one too).
    let pc = w.pc(w.session_pc(sid)?)?;
    if pc.hp == 0 || pc.buff.test(BuffFlag::Dead) {
        return Ok(());
    }
    skill_cast_request(w, sid, c, true, false)
}

/// A cast request: `use_mpsp` charges the cost, `nocheck` skips the learned-skill and replay checks.
pub fn skill_cast_request(w: &mut World, sid: SessionId, c: pk::SkillCast, use_mpsp: bool, nocheck: bool) -> HResult {
    let k = w.session_pc(sid)?;
    // security: level 0 passes `check_skill` for every learned skill but has no skill data level of its own
    if c.skill_lv == 0 {
        return Ok(());
    }
    let mut id = u32::from(c.skill_id);
    let gm = w.session(sid)?.account.as_ref().map_or(0, |a| a.gm_level);
    if !nocheck {
        let pc = w.pc(k)?;
        let replay = c.random == w.session(sid)?.combat.last_cast_random;
        if (!check_skill(pc, id, c.skill_lv) || replay) && gm < 2 {
            send_hack(w, sid);
            return Ok(());
        }
    }
    match crate::content::enshu::allow_skill_cast(w, k, id) {
        crate::content::enshu::SkillCastDecision::Block => {
            send_system_text(w, sid, "That skill cannot be used during a Knight Drill.");
            return Ok(());
        }
        crate::content::enshu::SkillCastDecision::Rewrite(n) => id = n,
        crate::content::enshu::SkillCastDecision::Allow => {}
    }
    stop_auto_attack(w, k);
    w.session_mut(sid)?.combat.last_cast_random = c.random;
    let Some(skill) = gd().skills.get_skill(id, c.skill_lv) else { return Err(HErr::Other("unknown skill")) };
    for n in ["Meditatioon", "Hiding", "fish", "Cloaking", "IAmTree", "Invisible"] {
        additions::end_and_remove(w, k, n);
    }
    w.remove_task(k, "Regeneration");
    let mut arg = SkillArg {
        arg_type: SkillArgType::Cast,
        s_actor: aid(w, k),
        d_actor: c.actor_id,
        x: c.x,
        y: c.y,
        skill: Some(skill.clone()),
        use_mpsp,
        ..Default::default()
    };
    // security: a self skill (data target 1) aimed at another actor is turned back on the caster and never reaches it
    if skill.data.target == 1 && arg.d_actor != 0xFFFF_FFFF {
        arg.d_actor = arg.s_actor;
    }
    let pc = w.pc(k)?;
    let (bsp, bmp) = (skill.data.sp, skill.data.mp);
    let (mut sp, mut mp) =
        if pc.possession_target != 0 { (cast_u16(i32::from(bsp) * 2), cast_u16(i32::from(bmp) * 2)) } else { (bsp, bmp) };
    if additions::has(w, k, "SwordEaseSp") {
        sp = cast_u16_f64(f64::from(bsp) * 0.7);
    }
    if additions::has(w, k, "元素解放") {
        sp = cast_u16(i32::from(bsp) * 2);
        mp = cast_u16(i32::from(bmp) * 2);
    }
    let id16 = id as u16;
    if pc.status.zen_list.contains(&id16) || pc.status.dark_zen_list.contains(&id16) {
        mp = cast_u16(i32::from(mp) * 2);
    }
    if additions::has(w, k, "EnergyExcess") {
        // an EnergyExcess level outside 0..5 stops the cast here
        let Some(r) = usize::try_from(pc.t_int["EnergyExcess"]).ok().and_then(|i| ENERGY_EXCESS.get(i)) else {
            return Ok(());
        };
        mp = mp.wrapping_add(cast_u16_f32(f32::from(bmp) * r));
    }
    if !use_mpsp {
        sp = 0;
        mp = 0;
    }
    let ep = i32::from(skill.data.ep);
    let result = check_skill_use(w, sid, k, &mut arg, i32::from(sp), i32::from(mp), ep);
    if result != 0 {
        arg.result = result as i16;
        on_actor_skill_use_self(w, sid, k, &arg);
        return Ok(());
    }
    // reset the partner's idle timer
    if let Some(p) = w.pc(k)?.partner
        && let Some(a) = crate::partner::partner_mut(w, p)
    {
        a.last_master_action_time = crate::partner::now();
    }
    let pc = w.pc(k)?;
    let st = &pc.status;
    let ct = skill.data.cast_time;
    let mut delay = skill_util::pc_cast_delay(ct, skill.data.flag & skill_flags::PHYSIC != 0, st.aspd, st.cspd);
    if id == 2559 {
        let f = match pc.gold() {
            90_000_000.. => 0.5,
            50_000_000.. => 0.6,
            5_000_000.. => 0.7,
            500_000.. => 0.8,
            50_000.. => 0.9,
            _ => 1.0,
        };
        delay = cast_u32_f32(delay as f32 * f);
    }
    if let Some(&rate) = st.delay_cancel_list.get(&id16) {
        delay = cast_u32_f32(delay as f32 * (1.0 - rate as f32 / 100.0));
    }
    if additions::has(w, k, "EaseCt") && id != 2238 {
        let Some(f) = usize::try_from(st.ease_ct_lv).ok().and_then(|i| EASE_CT.get(i)) else { return Ok(()) };
        delay = cast_u32_f32(delay as f32 * (1.0 - f));
        additions::remove(w, k, "EaseCt");
    }
    arg.delay = delay;
    let delay = cast_i32_u32(delay);
    broadcast(w, EventType::Skill, Some(&skill_event(&arg)), k, true);
    let combo = w.session(sid)?.combat.next_combo.contains(&id);
    // security: a second cast while one runs (3311 passes `check_skill_use` while casting) never swaps the pending
    // arg under the running cast's timer; the running cast keeps its own arg
    if ct > 0 && !combo && w.actor_rt(k)?.tasks.contains_key(SKILL_CAST) {
        return Ok(());
    }
    w.session_mut(sid)?.combat.next_combo.clear();
    // intentional: Parry sets `arg.delay` after the cast packet went out; only the pending cast's
    // later broadcast carries it
    let parry = additions::has(w, k, "Parry").then(|| cast_u32(skill.data.delay));
    if ct > 0 && !combo {
        if let Some(d) = parry {
            arg.delay = d;
        }
        let s = w.session_mut(sid)?;
        s.combat.pending_cast = Some(Box::new(arg));
        w.add_task(k, SKILL_CAST, Box::new(SkillCastTask { pc: k, sid }), delay, 0);
    } else {
        on_skill_cast_complete(w, sid, arg);
    }
    Ok(())
}

/// The cast checks, in order; the first failure returns its result code (0 = ok).
fn check_skill_use(w: &mut World, sid: SessionId, k: ActorKey, arg: &mut SkillArg, sp: i32, mp: i32, ep: i32) -> i32 {
    let Some(skill) = arg.skill.clone() else { return -1 };
    let id = skill.id();
    let now = Instant::now();
    let Ok(s) = w.session_mut(sid) else { return -1 };
    let combo = s.combat.next_combo.contains(&id);
    if s.combat.single_cd.get(&id).is_some_and(|&t| t > now) && !combo {
        return -30;
    }
    if id == 3372 {
        s.combat.single_cd.clear();
        return 0;
    }
    if now < s.combat.skill_delay && !combo {
        return -30;
    }
    let script = s.script.dialog.is_some();
    let Ok(pc) = w.pc(k) else { return -1 };
    let (sp_short, mp_short) = ((pc.sp as i64) < i64::from(sp), (pc.mp as i64) < i64::from(mp));
    if sp_short && mp_short {
        return -1;
    }
    if sp_short {
        return -16;
    }
    if mp_short {
        return -15;
    }
    if (pc.ep as i64) < i64::from(ep) {
        return -62;
    }
    if !skill_util::check_skill_can_cast_for_weapon(w, k, &skill) {
        return -5;
    }
    if additions::has(w, k, "Silence") {
        return -7;
    }
    if additions::has(w, k, "IaiMode") {
        if id != 2129 {
            return -7;
        }
        additions::end_and_remove(w, k, "IaiMode");
    }
    let Ok(pc) = w.pc(k) else { return -1 };
    if id != 3055
        && let Some(host) = possession_host(w, k)
        && w.resolve(host).is_some_and(|a| a.actor.hp == 0 || a.actor.buff.test(BuffFlag::Dead))
    {
        return -27;
    }
    if script {
        return -59;
    }
    if skill.no_possession() && (pc.buff.test(BuffFlag::GetReadyPossession) || pc.possession_target != 0) {
        return -25;
    }
    if skill.not_been_possessed() && !crate::world::actors::possessed_actors(w, k).is_empty() {
        return -24;
    }
    if w.actor_rt(k).is_ok_and(|rt| rt.tasks.contains_key(SKILL_CAST)) {
        return if id == 3311 { 0 } else { -8 };
    }
    let r = cast_target_err(w, k, &skill, arg.d_actor);
    if r != 0 {
        return r;
    }
    if !ground_cell_ok(w, k, &skill, arg.x, arg.y) {
        return -6; // "An invalid position was selected"
    }
    let d = w.maps.get(&pc.map_id).and_then(|m| m.get_actor(ActorId(arg.d_actor)));
    // a status-blocked cast is refused: the skill registry's `try_cast` answers -7 for it
    let r = (hooks().skill.try_cast)(w, id, k, d, arg);
    if r < 0 { r } else { 0 }
}

fn on_actor_skill_use_self(w: &mut World, sid: SessionId, k: ActorKey, arg: &SkillArg) {
    crate::combat::pc_view::on_actor_skill_use(w, sid, k, Some(&skill_event(arg)));
}

/// Finishes a cast after its cast time: target recheck, cost, the skill itself, delays and effects.
pub fn on_skill_cast_complete(w: &mut World, sid: SessionId, mut arg: SkillArg) {
    let Ok(k) = w.session_pc(sid) else { return };
    let Some(skill) = arg.skill.clone() else { return };
    // security: a caster that died or is changing map meanwhile casts nothing
    let dead = w.pc(k).map_or(true, |p| p.hp == 0 || p.buff.test(BuffFlag::Dead));
    if dead || w.session(sid).map_or(true, |s| s.state != SessionState::Loaded) {
        return;
    }
    for n in ["Meditatioon", "Hiding", "fish", "Cloaking", "IAmTree"] {
        additions::end_and_remove(w, k, n);
    }
    let map_id = w.resolve(k).map_or(0, |a| a.actor.map_id);
    if arg.d_actor != 0xFFFF_FFFF {
        let d = w.maps.get(&map_id).and_then(|m| m.get_actor(ActorId(arg.d_actor)));
        let bad = cast_target_err(w, k, &skill, arg.d_actor);
        match d {
            None => {
                // intentional: no return, the same arg is broadcast again below
                arg.result = -11;
                on_actor_skill_use_self(w, sid, k, &arg);
            }
            Some(_) if bad != 0 => {
                // security: the target is checked again after the cast time (it may have died, hidden or left);
                // the skill does not run
                arg.result = bad as i16;
                on_actor_skill_use_self(w, sid, k, &arg);
                return;
            }
            Some(d) => {
                arg.arg_type = SkillArgType::Active;
                crate::partner::partner_talking(w, sid, crate::partner::TalkEvent::BATTLE, 1, 20000);
                if arg.use_mpsp && !pay(w, sid, k, &arg, &skill, true) {
                    return;
                }
                skill_cast(w, k, d, &mut arg);
                // an offensive skill engages the partner like a normal attack (it keeps only a live mob)
                if !skill.support()
                    && let Some(k) = current_key(w, k)
                    && let Some(partner) = w.pc(k).ok().and_then(|p| p.partner)
                {
                    crate::partner::partner_on_master_attack(w, partner, d);
                }
            }
        }
    } else {
        arg.arg_type = SkillArgType::Active;
        if arg.use_mpsp && !pay(w, sid, k, &arg, &skill, false) {
            return;
        }
        skill_cast(w, k, k, &mut arg);
    }
    let Some(k) = current_key(w, k) else { return };
    // a ridden pet grows from its rider's skills
    if let Some(pet) = w.pc(k).ok().filter(|p| crate::pc::ride_pet(w, p)).and_then(|p| p.pet) {
        crate::partner::pet::process_pet_growth(w, pet, crate::partner::pet::PetGrowthReason::UseSkill);
    }
    let now = Instant::now();
    let Ok(pc) = w.pc(k) else { return };
    let st = &pc.status;
    let id = skill.id();
    let base = skill.data.delay.max(0) as f32;
    let mut delay = match st.delay_cancel_list.get(&(id as u16)) {
        Some(&r) => base * (1.0 - r as f32 / 100.0),
        None => base,
    };
    if skill.data.flag & skill_flags::PHYSIC == 0
        && let Some(v) = additions::variable(w, k, "OverWork", "OverWork")
    {
        delay = base * (1.0 - v as f32 / 100.0);
    }
    if st.aspd_skill_perc >= 1.0 {
        delay = base / st.aspd_skill_perc;
    }
    let single = skill.data.single_cd.max(0) as u64;
    if let Ok(s) = w.session_mut(sid) {
        s.combat.skill_delay = now + Duration::from_millis(delay.max(0.0) as u64);
        s.combat.single_cd.insert(id, now + Duration::from_millis(single));
    }
    broadcast(w, EventType::Skill, Some(&skill_event(&arg)), k, true);
    let self_target = arg.s_actor == arg.d_actor;
    if skill.data.effect != 0 && (skill.data.target == 4 || (skill.data.target == 2 && self_target)) {
        let d = w.maps.get(&map_id).and_then(|m| m.get_actor(ActorId(arg.d_actor))).unwrap_or(k);
        let e = MapEventArgs::Effect(crate::events::EffectArg {
            actor_id: arg.d_actor,
            effect_id: skill.data.effect,
            x: arg.x,
            y: arg.y,
            ..Default::default()
        });
        broadcast(w, EventType::ShowEffect, Some(&e), d, true);
    }
    // the partner's AutoCast chain
    crate::combat::autocast::on_cast_complete(w, k, &arg);
}

/// The cost step; false = refused (self 0x1389 sent). `full` is the targeted branch; the ground branch checks the
/// raw MP/SP only and takes no EP.
fn pay(w: &mut World, sid: SessionId, k: ActorKey, arg: &SkillArg, skill: &Skill, full: bool) -> bool {
    let Ok(pc) = w.pc(k) else { return false };
    let st = &pc.status;
    let id = skill.id();
    let (mut sp, mut mp) = (u32::from(skill.data.sp), u32::from(skill.data.mp));
    let ep = if full { u32::from(skill.data.ep) } else { 0 };
    if full {
        if st.sp_rate_down_iris < 100 {
            sp = cast_u32_f32(sp as f32 * (f32::from(st.sp_rate_down_iris) / 100.0));
        }
        if st.mp_rate_down_iris < 100 {
            mp = cast_u32_f32(mp as f32 * (f32::from(st.mp_rate_down_iris) / 100.0));
        }
        if st.double_up_list.contains(&(id as u16)) {
            sp = u32::from(sp.wrapping_mul(2) as u16);
        }
        if additions::has(w, k, "SwordEaseSp") {
            sp = u32::from(cast_u16_f64(f64::from(sp) * 0.7));
        }
        if additions::has(w, k, "HarvestMaster") {
            let f = (1.0 - f64::from(st.harvest_master_lv) * 0.05) as f32;
            mp = u32::from(cast_u16_f32(mp as f32 * f));
            sp = u32::from(cast_u16_f32(sp as f32 * f));
        }
        if id == 2527 && (pc.skills2_2.contains_key(&2355) || pc.dual_job_skills.iter().any(|s| s.id() == 2355)) {
            let lv = skill_util::lvmax(pc, 2355, &[skill_util::SkillList::Skills2_2]);
            sp = u32::from(cast_u16_f32(sp as f32 - (i64::from(sp) * i64::from(lv)) as f32 * 0.04));
        }
        if pc.possession_target != 0 {
            mp = u32::from(mp.wrapping_mul(2) as u16);
            sp = u32::from(sp.wrapping_mul(2) as u16);
        }
        if additions::has(w, k, "Zensss") {
            mp = mp.wrapping_mul(2);
        }
        if additions::has(w, k, "EnergyExcess") {
            // an EnergyExcess level outside 0..5 stops the cast here
            let Some(r) = usize::try_from(pc.t_int["EnergyExcess"]).ok().and_then(|i| ENERGY_EXCESS.get(i)) else {
                return false;
            };
            // intentional: charged on the reduced cost, while the cast request checked the base cost
            mp = mp.wrapping_add(u32::from(cast_u16_f32(mp as f32 * r)));
        }
    }
    let r = if pc.mp < mp && pc.sp < sp {
        -1
    } else if pc.mp < mp {
        -15
    } else if pc.sp < sp {
        -16
    } else if pc.ep < ep {
        -62
    } else {
        0
    };
    if r != 0 {
        let mut a = arg.clone();
        a.arg_type = SkillArgType::Cast;
        a.result = r;
        on_actor_skill_use_self(w, sid, k, &a);
        return false;
    }
    if let Ok(pc) = w.pc_mut(k) {
        pc.mp -= mp;
        pc.sp -= sp;
        pc.ep -= ep;
    }
    send_actor_hpmpsp(w, sid, k);
    true
}

/// Runs the skill (`proc_skill`); with no affected actors, the target alone becomes the affected list.
pub fn skill_cast(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg) {
    arg.s_actor = aid(w, s);
    if arg.d_actor != 0xFFFF_FFFF {
        arg.d_actor = aid(w, d);
    }
    let Some(skill) = arg.skill.clone() else { return };
    (hooks().skill.proc_skill)(w, skill.id(), s, Some(d), arg, skill.level);
    if arg.affected_actors.is_empty() && ![arg.s_actor, 0, 0xFFFF_FFFF].contains(&arg.d_actor) {
        arg.affected_actors = vec![d];
        arg.init();
    }
}

// ---- revive, dummy skill, reset ----

/// Ends a running cast and broadcasts a dummy use of `skill_id`.
pub fn send_skill_dummy(w: &mut World, sid: SessionId, skill_id: u32, level: u8) {
    let Ok(k) = w.session_pc(sid) else { return };
    let Some(&task) = w.actor_rt(k).ok().and_then(|rt| rt.tasks.get(SKILL_CAST)) else { return };
    if w.task_active(task) {
        w.remove_task(k, SKILL_CAST);
        if let Ok(s) = w.session_mut(sid) {
            s.combat.pending_cast = None;
        }
    }
    let arg = SkillArg {
        arg_type: SkillArgType::Active,
        s_actor: aid(w, k),
        d_actor: 0,
        skill: gd().skills.get_skill(skill_id, level),
        hp: vec![0],
        mp: vec![0],
        sp: vec![0],
        flag: vec![flag::NONE],
        ..Default::default()
    };
    broadcast(w, EventType::Skill, Some(&skill_event(&arg)), k, true);
}

/// Revives the PC with the revive skill (10002) at `level`: 10% to 100% of max HP.
pub fn send_revive(w: &mut World, sid: SessionId, level: u8) {
    let Ok(k) = w.session_pc(sid) else { return };
    let factor = match level {
        1 => 0.1,
        2 => 0.2,
        3 => 0.45,
        4 => 0.5,
        5 => 0.75,
        6 => 1.0,
        _ => 0.0,
    };
    let Ok(max_hp) = w.pc(k).map(|p| p.max_hp) else { return };
    let heal = (max_hp as f32 * factor) as u32;
    let heal_i = (max_hp as f32 * factor) as i32;
    revive_begin(w, k, heal);
    let arg = SkillArg {
        arg_type: SkillArgType::Active,
        s_actor: aid(w, k),
        d_actor: 0,
        skill: gd().skills.get_skill(10002, level).or_else(|| {
            Some(Skill { data: std::sync::Arc::new(lumeris_db::skill::SkillData { id: 10002, ..Default::default() }), level, ..Default::default() })
        }),
        affected_actors: vec![k],
        hp: vec![-heal_i],
        mp: vec![0],
        sp: vec![0],
        flag: vec![flag::HP_HEAL],
        ..Default::default()
    };
    broadcast(w, EventType::Skill, Some(&skill_event(&arg)), k, true);
    revive_end(w, k);
}

/// `send_revive` without its 10002 skill packet, for a revive to a given HP (PhoenixSummon): Dead and TurningPurple
/// cleared, STAND, BUFF_CHANGE, HP set, hpmpsp-update, AutoSave/Recover restarted, passives, player info.
pub fn revive_with_hp(w: &mut World, k: ActorKey, hp: u32) {
    revive_begin(w, k, hp);
    revive_end(w, k);
}

fn revive_begin(w: &mut World, k: ActorKey, hp: u32) {
    let Ok(pc) = w.pc_mut(k) else { return };
    pc.buff.set(BuffFlag::Dead, false);
    pc.buff.set(BuffFlag::TurningPurple, false);
    pc.motion = MotionType::STAND;
    broadcast(w, EventType::BuffChange, None, k, true);
    if let Ok(pc) = w.pc_mut(k) {
        pc.hp = hp;
    }
    hpmpsp(w, k);
}

fn revive_end(w: &mut World, k: ActorKey) {
    if w.actor_rt(k).is_ok_and(|rt| !rt.tasks.contains_key("AutoSave")) {
        crate::pc::tasks::add(w, k, crate::pc::tasks::AUTO_SAVE, Box::new(crate::pc::tasks::AutoSave { pc: k }));
    }
    if w.actor_rt(k).is_ok_and(|rt| !rt.tasks.contains_key("Recover")) {
        crate::pc::tasks::add(w, k, crate::pc::tasks::RECOVER, Box::new(crate::pc::tasks::Recover { pc: k }));
    }
    (hooks().skill.cast_passive_skills)(w, k);
    if let Some(sid) = w.session_of(k) {
        send_player_info(w, sid);
    }
}

/// Removes and refunds the skills of tree `job` (1 basic, 2 expert/technical, 3 third). No packet, no save.
pub fn reset_skill(w: &mut World, sid: SessionId, job: u8) {
    let Ok(k) = w.session_pc(sid) else { return };
    let Ok(pc) = w.pc_mut(k) else { return };
    let refund = |d: &mut lumeris_db::actor::SlotDict<u32, Skill>, tree: Option<&[(u32, u8)]>| -> u16 {
        let ids: Vec<u32> = d.keys().copied().filter(|id| tree.is_none_or(|t| t.iter().any(|&(i, _)| i == *id))).collect();
        let mut pts = 0u16;
        for id in ids {
            if let Some(s) = d.remove(&id) {
                pts = pts.wrapping_add(u16::from(s.level) + 2);
            }
        }
        pts
    };
    match job {
        1 => {
            let tree = gd().skills.skill_list(pc.job_basic());
            let n = refund(&mut pc.skills, Some(tree));
            pc.set_skill_point(pc.skill_point().wrapping_add(n));
        }
        2 if !pc.rebirth() => {
            let tree = gd().skills.skill_list(pc.job);
            let n = refund(&mut pc.skills2, Some(tree));
            // two independent checks; a job that is neither credits nothing
            if pc.job == pc.job_2x() {
                pc.set_skill_point2x(pc.skill_point2x().wrapping_add(n));
            }
            if pc.job == pc.job_2t() {
                pc.set_skill_point2t(pc.skill_point2t().wrapping_add(n));
            }
        }
        2 => {
            // only the entries of the expert and technical trees are refunded and removed
            let (tx, tt) = (gd().skills.skill_list(pc.job_2x()), gd().skills.skill_list(pc.job_2t()));
            let ids1: Vec<u32> = pc.skills2_1.keys().copied().filter(|id| tx.iter().any(|&(i, _)| i == *id)).collect();
            let n = refund(&mut pc.skills2_1, Some(tx));
            for id in ids1 {
                pc.skills2.remove(&id);
            }
            pc.set_skill_point2x(n);
            let ids2: Vec<u32> = pc.skills2_2.keys().copied().filter(|id| tt.iter().any(|&(i, _)| i == *id)).collect();
            let n = refund(&mut pc.skills2_2, Some(tt));
            for id in ids2 {
                pc.skills2.remove(&id);
            }
            pc.set_skill_point2t(n);
        }
        3 => {
            let tree = gd().skills.skill_list(pc.job_3());
            let n = refund(&mut pc.skills3, Some(tree));
            pc.set_skill_point3(pc.skill_point3().wrapping_add(n));
        }
        _ => {}
    }
    w.flush_events();
    (hooks().skill.cast_passive_skills)(w, k);
}

/// The PC death reaction. ODWar score, Enshu kill/zero-HP, the partner MASTERDEAD whisper and titles 26-28 are not
/// handled here.
pub fn on_pc_die(w: &mut World, sid: SessionId) {
    let Ok(k) = w.session_pc(sid) else { return };
    additions::clear_task_addition(w, k);
    (hooks().skill.cast_passive_skills)(w, k);
    if let Ok(pc) = w.pc_mut(k) {
        pc.battle_status = 0;
    }
    send_change_status(w, k);
    let Ok(pc) = w.pc(k) else { return };
    // intentional: a death event set for another map leaves the PC not marked dead
    let (ev, ev_map, map_id) = (pc.t_int["DeathEventID"], pc.t_int["DeathEventMapID"], pc.map_id);
    if ev != 0 && ev_map != 0 {
        if ev_map as u32 == map_id {
            let pc = w.pc_mut(k).ok();
            if let Some(pc) = pc {
                pc.t_int.remove("DeathEventID");
                pc.t_int.remove("DeathEventMapID");
            }
            crate::script::event_activate(w, sid, ev as u32);
        }
    } else if let Ok(pc) = w.pc_mut(k) {
        pc.buff.set(BuffFlag::Dead, true);
        pc.motion = MotionType::DEAD;
        pc.motion_loop = true;
        broadcast(w, EventType::BuffChange, None, k, true);
    }
    crate::partner::partner_talking(w, sid, crate::partner::TalkEvent::MASTERDEAD, 100, 0);
    let rate = w.pc(k).map_or(0, |pc| i32::from(pc.status.auto_revive_rate));
    if w.rnd(0, 99) < rate {
        if let Ok(pc) = w.pc_mut(k) {
            pc.battle_status = 0;
        }
        send_change_status(w, k);
        if let Ok(pc) = w.pc_mut(k) {
            pc.t_int["Revive"] = 5;
        }
        crate::script::event_activate(w, sid, 0xF100_0000);
    }
}

/// HPMPSP broadcast, plus the mob's own reaction: a boss starts MobRecover.
pub fn hpmpsp(w: &mut World, k: ActorKey) {
    broadcast(w, EventType::HpmpspUpdate, None, k, true);
    if w.resolve(k).is_some_and(|a| a.actor.as_mob().is_some()) {
        crate::combat::mob::on_hpmpsp_update(w, k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_skill_heart_own_line_only() {
        let mut pc = ActorPc::new();
        pc.job_joint = PcJob::NONE;
        pc.job = PcJob::SWORDMAN;
        assert!(check_skill(&pc, 10100, 1) && check_skill(&pc, 10102, 1) && check_skill(&pc, 10103, 1));
        assert!(check_skill(&pc, 10104, 0));
        assert!(!check_skill(&pc, 10104, 2), "level above 1");
        assert!(!check_skill(&pc, 10101, 1) && !check_skill(&pc, 10105, 1), "other lines");
        assert!(!check_skill(&pc, 10108, 1), "unreleased");
        assert!(!check_skill(&pc, 10100 + 65536, 1), "no u16 wrap");
        pc.job = PcJob::JOKER;
        assert!(check_skill(&pc, 10101, 1) && !check_skill(&pc, 10103, 1));
    }
}
