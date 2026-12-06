//! Knight Drill (Enshu): join/status, enrollment queue, matches, combat policy and the schedule task.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Datelike, NaiveDateTime};
use lumeris_db::data::gd;
use lumeris_db::event::{EnshuEndCondition, EnshuMap};
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_lib::Packet;

use super::knight_army::{self, FACTIONS, Faction, faction_of};
use crate::core::announce_all;
use crate::ids::{SessionId, TaskId};
use crate::packets::content as pk;
use crate::sched::MapTask;
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::{HResult, combat};

pub const K_MATCH: &str = "EnshuMatchID";
pub const K_FACTION: &str = "EnshuFaction";
const K_PET_LOCK: &str = "EnshuPetLock";
const PET_LOCK_MS: i32 = 30_000;
const RANK_CP: [u32; 4] = [100, 50, 30, 10];

/// Decision of `allow_skill_cast`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillCastDecision {
    Allow,
    Block,
    Rewrite(u32),
}

/// Drill mode: kill score, damage cap and exp per score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    General,
    Leader,
    Transport,
}

impl Mode {
    /// Mode by name, case-insensitive; an unknown name is General.
    pub fn from_name(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "leader" => Mode::Leader,
            "transport" => Mode::Transport,
            _ => Mode::General,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::General => "General",
            Mode::Leader => "Leader",
            Mode::Transport => "Transport",
        }
    }

    pub fn kill_score(self) -> i32 {
        match self {
            Mode::General => 100,
            Mode::Leader => 80,
            Mode::Transport => 0,
        }
    }

    pub fn cap_damage(self, d: i32) -> i32 {
        match self {
            Mode::General => d,
            Mode::Leader => d.min(500),
            Mode::Transport => 0,
        }
    }

    pub fn exp_per_score(self) -> f32 {
        match self {
            Mode::General => 0.6,
            Mode::Leader => 0.8,
            Mode::Transport => 0.4,
        }
    }
}

pub const MIN_SCORE_FOR_EXP: i32 = 100;

/// One scheduled drill.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Schedule {
    /// 0 = Sunday
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub template_map: u32,
    pub mode: String,
    pub world: bool,
}

/// Drill config. Defaults only, with no schedules: no config file is read, so a drill only starts from GM
/// commands.
#[derive(Debug, Clone)]
pub struct EnshuConfig {
    pub open_lead_min: i32,
    pub announce_lead_min: i32,
    pub min_players_per_faction: usize,
    pub schedules: Vec<Schedule>,
    pub blocked: BTreeSet<u32>,
    pub rewrite: BTreeMap<u32, u32>,
}

impl Default for EnshuConfig {
    fn default() -> Self {
        Self {
            open_lead_min: 2,
            announce_lead_min: 15,
            min_players_per_faction: 1,
            schedules: Vec::new(),
            blocked: BTreeSet::new(),
            rewrite: BTreeMap::new(),
        }
    }
}

/// One match. Lists keep insertion order (ranking ties follow it).
#[derive(Debug, Clone, Default)]
pub struct Match {
    pub instance_map: u32,
    pub mode: Mode,
    pub running: bool,
    pub start: Option<NaiveDateTime>,
    pub layout: Option<&'static EnshuMap>,
    pub faction: Vec<(ActorId, Faction)>,
    pub score: Vec<(ActorId, i32)>,
    pub deaths: BTreeMap<ActorId, i32>,
    pub statues: Vec<(ActorId, Faction)>,
    pub leaders: Vec<(ActorId, Faction)>,
    pub glints: Vec<(ActorId, Faction)>,
}

impl Match {
    pub fn faction_of(&self, id: ActorId) -> Faction {
        self.faction.iter().find(|(a, _)| *a == id).map_or(Faction::None, |x| x.1)
    }

    fn has(&self, id: ActorId) -> bool {
        self.faction.iter().any(|(a, _)| *a == id)
    }

    /// Adds to a score, clamped at 0.
    pub fn add_score(&mut self, id: ActorId, delta: i32) {
        match self.score.iter_mut().find(|(a, _)| *a == id) {
            Some(e) => e.1 = e.1.saturating_add(delta).max(0),
            None => self.score.push((id, delta.max(0))),
        }
    }

    pub fn faction_score(&self, f: Faction) -> i32 {
        self.score.iter().filter(|(a, _)| self.faction_of(*a) == f).map(|x| x.1).fold(0, i32::saturating_add)
    }

    fn max_sec(&self) -> i64 {
        self.layout.map_or(1800, |l| i64::from(l.max_duration_sec))
    }

    fn elapsed(&self, now: NaiveDateTime) -> i64 {
        self.start.map_or(0, |s| (now - s).num_seconds())
    }
}

fn distinct(v: &[(ActorId, Faction)]) -> usize {
    v.iter().map(|x| x.1).collect::<BTreeSet<_>>().len()
}

/// Enshu world state: config, matches, enrollment queues and the schedule task state.
#[derive(Debug, Default)]
pub struct EnshuWorld {
    pub config: EnshuConfig,
    pub matches: BTreeMap<u32, Match>,
    /// Open template maps; a join enrolls for the lowest id.
    pub open: BTreeSet<u32>,
    pub queues: BTreeMap<u32, Vec<ActorKey>>,
    fired: BTreeSet<(u8, String)>,
    scheduled: BTreeMap<u32, Schedule>,
}

/// The PC with actor id `id`, if online in a session.
fn pc_key(w: &World, id: ActorId) -> Option<ActorKey> {
    w.sessions.values().filter_map(|s| s.pc).find(|&k| k.id == id && w.resolve(k).is_some())
}

/// The match of a PC id, from its `K_MATCH` temp var.
fn match_of(w: &World, id: ActorId) -> Option<&Match> {
    let k = pc_key(w, id)?;
    let m = w.pc(k).ok()?.t_int[K_MATCH];
    (m != 0).then(|| w.content.enshu.matches.get(&(m as u32))).flatten()
}

fn in_match(w: &World, id: ActorId) -> bool {
    pc_key(w, id).and_then(|k| w.pc(k).ok()).is_some_and(|p| p.t_int[K_MATCH] != 0)
}

/// Drops a leaving PC from the queues.
pub fn forget(w: &mut World, k: ActorKey) {
    for q in w.content.enshu.queues.values_mut() {
        q.retain(|&x| x != k);
    }
}

// ---- client ----

/// Handles the drill join (0x22F5): 1 enrolls, 2 leaves the queue; the status is always sent back.
pub fn on_enshu_join(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let action = match p.get_u8_at(2) {
        Ok(a) if a <= 2 => a,
        _ => 0,
    };
    let k = w.session_pc(sid)?;
    let faction = faction_of(w.pc(k)?);
    let first = w.content.enshu.open.first().copied();
    match action {
        1 if faction == Faction::None => {
            send_system_text(w, sid, "You must enlist with a Knight Order before joining a drill.");
        }
        1 => match first {
            None => send_system_text(w, sid, "There is no Knight Drill accepting enrollment right now."),
            Some(t) => {
                let q = w.content.enshu.queues.entry(t).or_default();
                if !q.contains(&k) {
                    q.push(k);
                }
                send_system_text(w, sid, "You are enrolled for the next Knight Drill. Stand by.");
            }
        },
        2 => {
            if let Some(q) = first.and_then(|t| w.content.enshu.queues.get_mut(&t)) {
                q.retain(|&x| x != k);
            }
            send_system_text(w, sid, "You have left the Knight Drill queue.");
        }
        _ => {}
    }
    send_enshu_status(w, sid, chrono::Local::now().naive_local());
    Ok(())
}

/// Sends the drill status: the running match's faction blocks, else whether enrollment is open.
pub fn send_enshu_status(w: &mut World, sid: SessionId, now: NaiveDateTime) {
    let Ok(k) = w.session_pc(sid) else { return };
    let Ok(pc) = w.pc(k) else { return };
    let mine = faction_of(pc) as u8;
    let mid = pc.t_int[K_MATCH];
    let e = &w.content.enshu;
    let b = match e.matches.get(&(mid as u32)).filter(|m| mid != 0 && m.running) {
        Some(m) => {
            let remain = (m.max_sec() - m.elapsed(now)).max(0);
            let blocks = FACTIONS.map(|f| pk::EnshuBlock {
                faction: f as u8,
                score: m.faction_score(f) as u32,
                members: m.faction.iter().filter(|x| x.1 == f).count() as u16,
            });
            pk::enshu_status(3, mine, remain as u32, Some(&blocks))
        }
        None => pk::enshu_status(if e.open.is_empty() { 0 } else { 2 }, mine, 0, None),
    };
    w.send(sid, b);
}

// ---- manager ----

/// Starts a match and spawns the layout's statues, leaders and glints.
pub fn start_match(w: &mut World, instance: u32, mode: Mode, layout: Option<&'static EnshuMap>, now: NaiveDateTime) {
    let mut m = Match { instance_map: instance, mode, running: true, start: Some(now), layout, ..Default::default() };
    if let (Some(l), Some(info)) = (layout, w.maps.get(&instance).map(|m| m.info)) {
        let mut spawn = |objs: &[lumeris_db::event::EnshuObject], out: &mut Vec<(ActorId, Faction)>| {
            for o in objs {
                let (x, y) = (pos_x8to16(o.x, info.width), pos_y8to16(o.y, info.height));
                if let Some(mob) = crate::world::spatial::spawn_mob(w, instance, o.mob_id, x, y, 0, None) {
                    out.push((mob.id, Faction::from_bits(o.faction)));
                }
            }
        };
        spawn(&l.statues, &mut m.statues);
        spawn(&l.leaders, &mut m.leaders);
        spawn(&l.glints, &mut m.glints);
    }
    w.content.enshu.matches.insert(instance, m);
}

/// Puts a PC in a match under a faction.
pub fn join_match(w: &mut World, instance: u32, pc: ActorKey, f: Faction) {
    let Some(m) = w.content.enshu.matches.get_mut(&instance) else { return };
    match m.faction.iter_mut().find(|(a, _)| *a == pc.id) {
        Some(e) => e.1 = f,
        None => m.faction.push((pc.id, f)),
    }
    if let Ok(p) = w.pc_mut(pc) {
        p.t_int[K_MATCH] = instance as i32;
        p.t_int[K_FACTION] = f as i32;
    }
}

/// True when a running match meets its layout's end condition (timer when it has no layout).
pub fn check_end_condition(m: &Match, now: NaiveDateTime) -> bool {
    if !m.running {
        return false;
    }
    match m.layout.map_or(EnshuEndCondition::Timer, |l| l.end_condition) {
        EnshuEndCondition::AllStatuesDown => distinct(&m.statues) <= 1,
        EnshuEndCondition::LeaderDead => distinct(&m.leaders) <= 1,
        EnshuEndCondition::Timer => m.elapsed(now) >= m.max_sec(),
    }
}

/// Match-end EXP: `score * exp_per_score * max(0, 1 - deaths * 0.01)` in f32, left to right, truncated to u32;
/// 0 below `MIN_SCORE_FOR_EXP`.
pub fn end_exp(mode: Mode, score: i32, deaths: i32) -> u32 {
    if score < MIN_SCORE_FOR_EXP {
        return 0;
    }
    let mul = (1f32 - deaths as f32 * 0.01f32).max(0.0);
    (score as f32 * mode.exp_per_score() * mul) as u32
}

/// Ends a match: rank CP and EXP to online PCs, then each faction's score as season points.
pub fn end_match(w: &mut World, instance: u32, now: NaiveDateTime) {
    let Some(mut m) = w.content.enshu.matches.remove(&instance) else { return };
    m.running = false;
    let mut ranked = m.score.clone();
    ranked.sort_by_key(|x| std::cmp::Reverse(x.1)); // stable: ties keep insertion order
    for (rank, (id, score)) in ranked.into_iter().enumerate() {
        let cp = RANK_CP.get(rank).copied().unwrap_or(0);
        let Some(k) = w.maps.get(&instance).and_then(|mp| mp.get_actor(id)) else { continue };
        let Ok(pc) = w.pc_mut(k) else { continue };
        if !pc.online {
            continue;
        }
        if cp > 0 {
            pc.set_cp(pc.cp().wrapping_add(cp));
        }
        let exp = end_exp(m.mode, score, m.deaths.get(&id).copied().unwrap_or(0));
        if exp > 0 {
            combat::exp::apply_exp(w, k, u64::from(exp), u64::from(exp), 1.0);
        }
        if let Some(sid) = w.session_of(k) {
            let t = format!("Knight Drill finished. Rank {}, score {score}, CP +{cp}, EXP +{exp}.", rank + 1);
            send_system_text(w, sid, &t);
        }
        if let Ok(pc) = w.pc_mut(k) {
            pc.t_int[K_MATCH] = 0;
            pc.t_int[K_FACTION] = 0;
        }
    }
    for f in FACTIONS {
        let s = m.faction_score(f);
        if s > 0 {
            knight_army::add_season_points(w, f, s, now);
        }
    }
}

/// Adds the mode's kill score to a killer in a running match.
fn on_player_killed(w: &mut World, map: u32, killer: ActorId) {
    if let Some(m) = w.content.enshu.matches.get_mut(&map).filter(|m| m.running)
        && m.has(killer)
    {
        let s = m.mode.kill_score();
        m.add_score(killer, s);
    }
}

// ---- combat policy ----

/// Drill target check; outside a match every target is valid
pub fn is_valid_target(w: &crate::world::World, src: lumeris_db::ids::ActorId, dst: lumeris_db::ids::ActorId) -> bool {
    if !in_match(w, src) || !in_match(w, dst) {
        return true;
    }
    match_of(w, src).is_none_or(|m| m.faction_of(src) != m.faction_of(dst))
}

/// Drill damage adjust: same faction deals 0, the mode caps the rest, a hit cancels the target's skill cast and
/// scores the attacker (damage / 100, at least 1). It scores, so it needs the world mutably.
pub fn adjust_damage(w: &mut crate::world::World, src: lumeris_db::ids::ActorId, dst: lumeris_db::ids::ActorId, dmg: i32) -> i32 {
    if !in_match(w, src) || !in_match(w, dst) {
        return dmg;
    }
    let Some(m) = match_of(w, src).filter(|m| m.running) else {
        return dmg;
    };
    if m.faction_of(src) == m.faction_of(dst) {
        return 0;
    }
    let (map, dmg) = (m.instance_map, m.mode.cap_damage(dmg));
    if dmg > 0
        && let Some(d) = pc_key(w, dst)
        && w.actor_rt(d).is_ok_and(|rt| rt.tasks.contains_key("SkillCast"))
    {
        combat::skill::cancel_skill_cast(w, d);
    }
    if let Some(m) = w.content.enshu.matches.get_mut(&map) {
        m.add_score(src, (dmg / 100).max(1));
    }
    dmg
}

/// Skill cast policy in a match: blocked skills are refused, mapped skills are cast as another id.
pub fn allow_skill_cast(w: &crate::world::World, pc: lumeris_db::ids::ActorKey, skill: u32) -> SkillCastDecision {
    if !in_match(w, pc.id) {
        return SkillCastDecision::Allow;
    }
    let c = &w.content.enshu.config;
    if c.blocked.contains(&skill) {
        SkillCastDecision::Block
    } else {
        c.rewrite.get(&skill).map_or(SkillCastDecision::Allow, |&to| SkillCastDecision::Rewrite(to))
    }
}

/// A PC reached 0 HP: ODWar score -200, match deaths + 1, kill score to the killer.
pub fn on_actor_zero_hp(w: &mut crate::world::World, victim: lumeris_db::ids::ActorId, killer: Option<lumeris_db::ids::ActorId>) {
    let Some(k) = pc_key(w, victim) else { return };
    let Ok(map) = w.pc(k).map(|p| p.map_id) else { return };
    super::odwar::update_score(w, map, victim, -200);
    let mid = w.pc(k).map_or(0, |p| p.t_int[K_MATCH]);
    if let Some(m) = w.content.enshu.matches.get_mut(&(mid as u32)).filter(|m| mid != 0 && m.running) {
        *m.deaths.entry(victim).or_insert(0) += 1;
        // possessions stay as they are on death: there is no sender to force-release them.
    }
    if mid != 0
        && let Some(killer) = killer
    {
        on_player_killed(w, map, killer);
    }
}

/// A mob died: the match that owns the object id (statue, leader or glint) drops it; a statue or leader also scores
/// an attacker of another faction.
pub fn on_mob_death(w: &mut crate::world::World, mob: lumeris_db::ids::ActorId, last_attacker: Option<lumeris_db::ids::ActorKey>) {
    let now = chrono::Local::now().naive_local();
    let map = last_attacker.and_then(|k| w.resolve(k)).map(|a| a.actor.map_id);
    let owned = |m: &Match| [&m.statues, &m.leaders, &m.glints].iter().any(|v| v.iter().any(|x| x.0 == mob));
    let Some(id) = w
        .content
        .enshu
        .matches
        .values()
        .filter(|m| m.running && owned(m) && map.is_none_or(|mp| mp == m.instance_map))
        .map(|m| m.instance_map)
        .next()
    else {
        return;
    };
    let Some(m) = w.content.enshu.matches.get_mut(&id) else { return };
    let take = |v: &mut Vec<(ActorId, Faction)>| v.iter().position(|x| x.0 == mob).map(|i| v.remove(i).1);
    let (owner, bonus) = if let Some(f) = take(&mut m.statues) {
        (f, 50)
    } else if let Some(f) = take(&mut m.leaders) {
        (f, 100)
    } else {
        take(&mut m.glints);
        return;
    };
    if let Some(a) = last_attacker.map(|k| k.id)
        && m.has(a)
        && m.faction_of(a) != owner
    {
        m.add_score(a, bonus);
    }
    if bonus == 50 {
        announce_all(w, "A Knight Drill statue has fallen!");
    }
    if w.content.enshu.matches.get(&id).is_some_and(|m| check_end_condition(m, now)) {
        end_match(w, id, now);
    }
}

/// Re-equip lock of 30 s after `lock_partner_reequip`, compared on the wrapping i32 millisecond tick.
pub fn partner_locked(w: &crate::world::World, pc: lumeris_db::ids::ActorKey, now_ms: u64) -> bool {
    let Ok(p) = w.pc(pc) else { return false };
    let started = p.t_int[K_PET_LOCK];
    p.t_int[K_MATCH] != 0 && started != 0 && (now_ms as i32).wrapping_sub(started) < PET_LOCK_MS
}

/// Starts the partner re-equip lock (called on partner unequip during a match).
pub fn lock_partner_reequip(w: &mut World, pc: ActorKey, now_ms: u64) {
    if let Ok(p) = w.pc_mut(pc)
        && p.t_int[K_MATCH] != 0
    {
        let tc = now_ms as i32;
        p.t_int[K_PET_LOCK] = if tc == 0 { 1 } else { tc };
    }
}

/// True while the PC is in a running match (checked by skills such as Strong Body, Holy Feather and Invisible).
pub fn is_player_in_match(w: &crate::world::World, pc: lumeris_db::ids::ActorKey) -> bool {
    w.content.enshu.matches.values().any(|m| m.running && m.has(pc.id))
}

/// True when both PCs are in the same running match under the same faction.
pub fn are_faction_allies(w: &crate::world::World, a: lumeris_db::ids::ActorKey, b: lumeris_db::ids::ActorKey) -> bool {
    w.content
        .enshu
        .matches
        .values()
        .filter(|m| m.running)
        .find(|m| m.has(a.id) && m.has(b.id))
        .is_some_and(|m| m.faction_of(a.id) == m.faction_of(b.id))
}

// ---- schedule task ----

/// Schedule task: period 60000 ms, due 10000 ms. Runs as a map task, so it holds the world lock like every
/// handler. The core startup registers it.
pub struct EnshuTask;

pub const TASK_PERIOD_MS: u64 = 60_000;
pub const TASK_DUE_MS: u64 = 10_000;

impl MapTask for EnshuTask {
    fn name(&self) -> &str {
        "Enshu"
    }

    fn call(&mut self, w: &mut World, _me: TaskId) -> HResult {
        let now = chrono::Local::now().naive_local();
        poll_schedules(w, now);
        poll_running(w, now);
        Ok(())
    }
}

/// Announces, opens enrollment for and starts today's scheduled drills; each step fires once per schedule.
pub fn poll_schedules(w: &mut World, now: NaiveDateTime) {
    let cfg = w.content.enshu.config.clone();
    for s in &cfg.schedules {
        if now.weekday().num_days_from_sunday() != s.day {
            continue;
        }
        let Some(start) = now.date().and_hms_opt(s.hour, s.minute, 0) else { continue };
        let mins = (start - now).num_milliseconds() as f64 / 60_000.0;
        let key = format!("{}:{}:{}:{}", s.day, s.hour, s.minute, s.template_map);
        let e = &mut w.content.enshu;
        if mins <= f64::from(cfg.announce_lead_min) && mins > f64::from(cfg.open_lead_min) && e.fired.insert((0, key.clone()))
        {
            let t = format!("A Knight Drill ({}) begins in {} minutes. Enlist and stand by.", s.mode, mins.ceil() as i32);
            announce_all(w, &t);
        }
        let e = &mut w.content.enshu;
        if mins <= f64::from(cfg.open_lead_min) && mins > 0.0 && e.fired.insert((1, key.clone())) {
            e.open.insert(s.template_map);
            e.queues.entry(s.template_map).or_default();
            announce_all(w, "Knight Drill enrollment is now open!");
        }
        if mins <= 0.0 && mins > -1.0 && w.content.enshu.fired.insert((2, key.clone())) {
            start_scheduled(w, s, now);
        }
        if mins < -2.0 {
            w.content.enshu.fired.retain(|(_, k)| *k != key);
        }
    }
}

/// Starts a scheduled drill: needs two factions with enough eligible queued PCs, creates the instance and warps
/// each faction to its spawn.
fn start_scheduled(w: &mut World, s: &Schedule, now: NaiveDateTime) {
    let e = &mut w.content.enshu;
    e.open.remove(&s.template_map);
    let queued = e.queues.get_mut(&s.template_map).map(std::mem::take).unwrap_or_default();
    // security: only a living, unpossessed PC that is not on a dungeon, instance or flying-garden map is taken, so no
    // PC is pulled out of an instance or dungeon and no dead PC stays marked in a match after a failed warp.
    let players: Vec<ActorKey> = queued
        .into_iter()
        .filter(|&k| {
            w.pc(k).is_ok_and(|p| {
                p.online
                    && p.hp > 0
                    && p.possession_target == 0
                    && !crate::content::daily_dungeon::is_forbidden_source_map(w, p.map_id)
            })
        })
        .collect();
    let mut by_faction: Vec<(Faction, Vec<ActorKey>)> = Vec::new();
    for &k in &players {
        let Ok(f) = w.pc(k).map(faction_of) else { continue };
        if f == Faction::None {
            continue;
        }
        match by_faction.iter_mut().find(|(x, _)| *x == f) {
            Some(g) => g.1.push(k),
            None => by_faction.push((f, vec![k])),
        }
    }
    let min = w.content.enshu.config.min_players_per_faction;
    if by_faction.iter().filter(|(_, g)| g.len() >= min).count() < 2 {
        announce_all(w, "Knight Drill cancelled: not enough enlisted players.");
        return;
    }
    let Some(&creator) = players.first() else { return };
    let Ok(cmap) = w.pc(creator).map(|p| p.map_id) else { return };
    let instance = crate::world::instance::create_map_instance(
        w,
        crate::world::instance::InstanceCreator::Pc(creator),
        s.template_map,
        cmap,
        100,
        100,
        false,
        999,
        false,
    );
    if instance == 0 {
        announce_all(w, "Knight Drill could not be created.");
        return;
    }
    let layout = gd().enshu.get(&s.template_map);
    let mode = Mode::from_name(&s.mode);
    start_match(w, instance, mode, layout, now);
    let Some(info) = w.maps.get(&instance).map(|m| m.info) else { return };
    for (f, group) in by_faction {
        let (x, y) = layout.and_then(|l| l.spawns.get(&(f as i32))).copied().unwrap_or((128, 128));
        let (x, y) = (pos_x8to16(x, info.width), pos_y8to16(y, info.height));
        for k in group {
            join_match(w, instance, k, f);
            crate::world::map_change::send_actor_to_map(w, k, instance, x, y, false);
        }
    }
    w.content.enshu.scheduled.insert(instance, s.clone());
    announce_all(w, &format!("The Knight Drill ({}) has begun!", mode.name()));
}

/// Ends scheduled matches whose end condition holds; a world drill records the top faction as world winner.
pub fn poll_running(w: &mut World, now: NaiveDateTime) {
    let ids: Vec<(u32, bool)> = w.content.enshu.scheduled.iter().map(|(k, s)| (*k, s.world)).collect();
    for (id, world) in ids {
        let ended = match w.content.enshu.matches.get(&id) {
            Some(m) if m.running => check_end_condition(m, now),
            _ => {
                w.content.enshu.scheduled.remove(&id);
                continue;
            }
        };
        if !ended {
            continue;
        }
        if world && let Some(m) = w.content.enshu.matches.get(&id) {
            let mut best = (Faction::None, -1);
            for f in FACTIONS {
                let s = m.faction_score(f);
                if s > best.1 {
                    best = (f, s);
                }
            }
            knight_army::record_world_win(w, best.0, now);
        }
        end_match(w, id, now);
        w.content.enshu.scheduled.remove(&id);
    }
}
