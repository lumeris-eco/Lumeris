//! Mob spawning, death, corpse, respawn, recovery and the mob swing task.

use lumeris_db::actor::{Actor, ActorMob};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::data::xml::{attr, elements, inner_text, name_lc, parse_document, parse_xml_bytes};
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_db::map::MapInfo;

use crate::HResult;
use crate::combat::{MobCallbackKind, additions, calc, exp, skill};
use crate::config::cfg;
use crate::events::{EventType, MapEventArgs, SkillArg};
use crate::hooks::{AiModeId, SpawnAi, hooks};
use crate::ids::TaskId;
use crate::sched::MapTask;
use crate::world::actors::{current_key, delete_actor, drop_actor, insert_actor, register_actor};
use crate::world::broadcast::broadcast;
use crate::world::ground_item::{ItemDropArgs, add_item_drop};
use crate::world::visibility::{on_actor_visibility_change, send_visible_actors_to_actor};
use crate::world::{HandlerKind, World};

/// The spawn data of a mob: its AI state when it has one, else what the spawn loader stored.
fn spawn_of(w: &World, mob: ActorKey) -> Option<SpawnAi> {
    if let Some(st) = (hooks().ai.state)(w, mob) {
        return Some(SpawnAi {
            mode: st.mode,
            master: st.master,
            x_ori: st.x_ori,
            y_ori: st.y_ori,
            x_spawn: st.x_spawn,
            y_spawn: st.y_spawn,
            move_range: st.move_range,
            spawn_delay_ms: st.spawn_delay_ms,
            noreturn: st.noreturn,
            mode_override: None,
        });
    }
    w.actor_rt(mob).ok()?.combat.spawn.clone()
}

/// A random cell in the box of radius `r` around `(cx, cy)`, clamped to the map (both bounds inclusive).
fn roll_cell(w: &mut World, info: &MapInfo, cx: i32, cy: i32, r: i32) -> (u8, u8) {
    let (min_x, max_x) = ((cx - r).max(0), (cx + r).min(i32::from(info.width) - 1));
    let (min_y, max_y) = ((cy - r).max(0), (cy + r).min(i32::from(info.height) - 1));
    (w.rnd(min_x, max_x) as u8, w.rnd(min_y, max_y) as u8)
}

fn walkable(info: &MapInfo, x: u8, y: u8) -> bool {
    info.walkable_at(x, y) == Some(2)
}

// ---- spawning ----

/// One `<spawn>` element of a spawn XML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnDef {
    pub mob_id: u32,
    pub map: u32,
    pub x: u8,
    pub y: u8,
    pub amount: i32,
    pub range: i32,
    pub delay: i32,
    pub rate: i32,
    pub announce: String,
}

/// Parses a spawn file; a bad number ends the file (the elements before it are kept).
pub fn parse_spawns(bytes: &[u8], set_map: u32) -> Vec<SpawnDef> {
    let mut out = Vec::new();
    let Ok(text) = parse_xml_bytes(bytes) else { return out };
    let Ok(doc) = parse_document(&text) else { return out };
    let root = doc.root_element();
    if root.tag_name().name() != "Spawns" {
        return out;
    }
    for i in elements(root).filter(|i| name_lc(*i) == "spawn") {
        let mut d = SpawnDef { mob_id: 0, map: 0, x: 0, y: 0, amount: 0, range: 0, delay: 30, rate: 100, announce: String::new() };
        let ok = (|| -> Option<()> {
            if let Some(r) = attr(i, "rate").filter(|r| !r.is_empty()) {
                d.rate = r.trim().parse().ok()?;
            }
            for k in elements(i) {
                let t = inner_text(k);
                let t = t.trim();
                match name_lc(k).as_str() {
                    "id" => d.mob_id = t.parse().ok()?,
                    "map" => d.map = if set_map != 0 { set_map } else { t.parse().ok()? },
                    "x" => d.x = t.parse().ok()?,
                    "y" => d.y = t.parse().ok()?,
                    // security: checked, so a huge amount cannot wrap or run away
                    "amount" => d.amount = t.parse::<i32>().ok()?.checked_mul(cfg().mob_amount)?,
                    "range" => d.range = t.parse().ok()?,
                    "delay" => d.delay = t.parse().ok()?,
                    "announce" => d.announce = t.to_owned(),
                    _ => {}
                }
            }
            Some(())
        })();
        if ok.is_none() {
            tracing::error!("spawn file: bad <spawn> element, rest of the file skipped");
            break;
        }
        if d.map == 0 {
            d.map = set_map;
        }
        out.push(d);
    }
    out
}

/// Spawns the parsed `defs`, filtered by delay (`load_delay` / `load_no_delay`) and rate; returns the mobs spawned.
pub fn spawn_defs(w: &mut World, defs: &[SpawnDef], load_delay: bool, load_no_delay: bool) -> usize {
    let mut total = 0;
    for d in defs {
        let mut rate = d.rate;
        if d.map == 0 || (!load_delay && d.delay != 0) || (!load_no_delay && d.delay == 0) {
            continue;
        }
        if d.delay == 0 {
            rate = 100;
        }
        if rate <= w.rnd(0, 99) || !w.hosted_maps.contains(&d.map) {
            continue;
        }
        for _ in 0..d.amount {
            if !gd().mobs.contains(d.mob_id) {
                break;
            }
            let Some(info) = w.maps.get(&d.map).map(|m| m.info) else { continue };
            if d.x == 0 && d.y == 0 && d.range == 0 {
                break;
            }
            let (cx, cy) = (i32::from(d.x), i32::from(d.y));
            let (mut x, mut y) = roll_cell(w, info, cx, cy, d.range);
            let mut counter = 0;
            while !walkable(info, x, y) || info.is_in_no_spawn_zone(x, y) {
                if counter > 1000 || d.range == 0 {
                    break;
                }
                (x, y) = roll_cell(w, info, cx, cy, d.range);
                counter += 1;
            }
            if counter > 1000 || !walkable(info, x, y) || info.is_in_no_spawn_zone(x, y) {
                continue;
            }
            let spawn = SpawnAi {
                mode: gd().mob_ai.get(d.mob_id).map(|_| d.mob_id as AiModeId),
                master: None,
                x_ori: pos_x8to16(d.x, info.width),
                y_ori: pos_y8to16(d.y, info.height),
                x_spawn: pos_x8to16(x, info.width),
                y_spawn: pos_y8to16(y, info.height),
                move_range: d.range.wrapping_mul(100) as i16,
                spawn_delay_ms: d.delay.saturating_mul(1000),
                noreturn: false,
                mode_override: None,
            };
            if let Some(k) = place_spawn(w, d.map, d.mob_id, spawn) {
                w.combat.spawns.entry(d.map).or_default().push(k);
                total += 1;
            }
        }
    }
    total
}

/// Creates, registers and starts one spawned mob at `spawn.x_spawn/y_spawn`.
pub fn place_spawn(w: &mut World, map_id: u32, mob_id: u32, spawn: SpawnAi) -> Option<ActorKey> {
    let mut mob = ActorMob::from_data(&gd().mobs, mob_id)?;
    mob.map_id = map_id;
    mob.x = spawn.x_spawn;
    mob.y = spawn.y_spawn;
    // random facing 0..=7
    mob.dir = w.rnd(0, 7) as u16;
    let k = insert_actor(w, Actor::Mob(Box::new(mob)), HandlerKind::Mob);
    if let Ok(rt) = w.actor_rt_mut(k) {
        rt.combat.spawn = Some(spawn.clone());
    }
    (hooks().ai.init_spawned)(w, k, spawn);
    register_actor(w, k, map_id);
    let k = current_key(w, k)?;
    let a = w.actor_mut(k).ok()?;
    a.invisible = false;
    a.sight_range = 2500;
    on_actor_visibility_change(w, k);
    (hooks().ai.start)(w, k);
    Some(k)
}

/// The data root of the boot spawn load, kept for `load_spawn_file`.
static SPAWN_ROOT: std::sync::OnceLock<lumeris_db::data::DataRoot> = std::sync::OnceLock::new();

/// Spawns one spawn file (path relative to the data root) with every spawn moved to `set_map` (0 = the maps named in
/// the file). Returns the mobs spawned; 0 before the boot spawn load or when the file cannot be read.
// the file is read under the world lock: spawn files are a few KiB and only a handful of quest scripts load them
pub fn load_spawn_file(w: &mut World, file: &str, set_map: u32) -> usize {
    let Some(root) = SPAWN_ROOT.get() else { return 0 };
    match root.read(file) {
        Ok(b) => spawn_defs(w, &parse_spawns(&b, set_map), true, true),
        Err(e) => {
            tracing::error!("{file}: {e}");
            0
        }
    }
}

/// Spawns every `*.xml` under `dir`. Called at boot after the maps are loaded.
pub fn load_spawns(w: &mut World, root: &lumeris_db::data::DataRoot, dir: &str) -> usize {
    let _ = SPAWN_ROOT.set(root.clone());
    let files = match root.search(dir, "*.xml", true) {
        Ok(f) => f,
        Err(e) => {
            tracing::error!("{dir}: {e}");
            return 0;
        }
    };
    let mut total = 0;
    for f in files {
        match root.read(&f) {
            Ok(b) => total += spawn_defs(w, &parse_spawns(&b, 0), true, true),
            Err(e) => tracing::error!("{f}: {e}"),
        }
    }
    tracing::info!("{total} mobs spawned...");
    total
}

// ---- death ----

/// The pc argument of a mob callback: the last attacker if a PC (or a shadow's PC master).
fn callback_pc(w: &World, mob: ActorKey) -> Option<ActorKey> {
    let last = (hooks().ai.state)(w, mob)?.last_attacker?;
    w.pc(last).is_ok().then_some(last)
}

/// A mob's death, with exp and drops.
pub fn on_die(w: &mut World, mob: ActorKey) {
    on_die_with(w, mob, true);
}

/// A mob's death: `loot == false` skips exp and drops.
pub fn on_die_with(w: &mut World, mob: ActorKey, loot: bool) {
    let Some(a) = w.resolve(mob) else { return };
    if a.actor.buff.test(BuffFlag::Dead) {
        return;
    }
    let owner = a.actor.as_mob().and_then(|m| m.owner);
    if let Ok(x) = w.actor_mut(mob) {
        x.buff.set(BuffFlag::Dead, true);
    }
    if let Some(o) = owner
        && let Ok(oa) = w.actor_mut(o)
    {
        oa.slaves.retain(|&s| s != mob);
    }
    if let Some(g) = (hooks().ai.first_attacker)(w, mob).filter(|&g| w.resolve(g).is_some_and(|a| matches!(a.actor, Actor::Golem(_)))) {
        // the golem that hit first gets StoneStatueKillCD for `rnd(10000, 45000)` ms
        let ms = w.rnd(10000, 45000);
        if let Some(b) = additions::factory::create(w, g, "StoneStatueKillCD", u64::try_from(ms).unwrap_or(0)) {
            additions::apply(w, g, b);
        }
    }
    // Rebone: the mob revives at full HP as an undead Zombie instead of dying
    if additions::has(w, mob, "Rebone") {
        if let Ok(x) = w.actor_mut(mob) {
            x.buff.set(BuffFlag::Dead, false);
            x.hp = x.max_hp;
        }
        additions::remove(w, mob, "Rebone");
        broadcast(w, EventType::BuffChange, None, mob, false);
        additions::apply(w, mob, additions::concrete::zombie());
        if let Ok(x) = w.actor_mut(mob) {
            x.status.undead = true;
        }
        if let Some(st) = (hooks().ai.state_mut)(w, mob) {
            st.damage_table.clear();
            st.hate.clear();
            st.first_attacker = None;
        }
        return;
    }
    if let Some(cb) = w.actor_rt(mob).ok().and_then(|rt| rt.mob_hooks.dying) {
        let _ = cb;
        let pc = callback_pc(w, mob);
        crate::script::runner::fire_mob_hook(w, mob, MobCallbackKind::Dying, pc);
    }
    (hooks().ai.pause)(w, mob);
    if loot {
        exp::process_mob_exp(w, mob);
        drops(w, mob);
    }
    additions::clear_task_addition(w, mob);
    broadcast(w, EventType::BuffChange, None, mob, false);
    w.add_task(mob, "DeleteCorpse", Box::new(DeleteCorpse { mob }), 5000, 5000);
    let delay = spawn_of(w, mob).map_or(0, |s| s.spawn_delay_ms);
    let map_id = w.resolve(mob).map_or(0, |a| a.actor.map_id);
    if delay != 0 && !crate::content::daily_dungeon::is_daily_dungeon_map(w, map_id) {
        w.add_task(mob, "Respawn", Box::new(Respawn { mob }), delay, delay);
    }
    if let Some(st) = (hooks().ai.state_mut)(w, mob) {
        st.first_attacker = None;
        st.damage_table.clear();
    }
    let id = mob.id;
    let last = (hooks().ai.state)(w, mob).and_then(|s| s.last_attacker);
    if let Ok(x) = w.actor_mut(mob) {
        x.status.attacking_actors.clear();
        x.visible_actors.clear();
    }
    // ODWar symbol-down never runs from a mob death; telling symbol mobs apart needs the AI mode flags
    crate::content::enshu::on_mob_death(w, id, last);
}

/// The loot step of a mob death: special loot, stamp drop, then the drop table.
fn drops(w: &mut World, mob: ActorKey) {
    let Some(a) = w.resolve(mob) else { return };
    let Some(data) = a.actor.as_mob().and_then(|m| m.base_data.clone()) else { return };
    let map_id = a.actor.map_id;
    let table = (hooks().ai.state)(w, mob).map(|s| s.damage_table.clone()).unwrap_or_default();
    let on_map_pc = |w: &World, id| w.maps.get(&map_id).and_then(|m| m.get_actor(id)).is_some_and(|k| w.pc(k).is_ok());
    let allow = table.iter().any(|(&id, &d)| d > 0 && on_map_pc(w, id));
    // only damage by a PC on the map allows drops (an owner's partner trail does not count); daily dungeons never drop
    if !allow || crate::content::daily_dungeon::is_daily_dungeon_map(w, map_id) {
        return;
    }
    let owner = (hooks().ai.first_attacker)(w, mob).filter(|&o| w.pc(o).is_ok());
    let pc_args = owner.and_then(|o| {
        let p = w.pc(o).ok()?;
        let gm = w.session_of(o).and_then(|s| w.session(s).ok()?.account.as_ref().map(|a| i32::from(a.gm_level)))?;
        Some((gm, i32::from(p.level()), crate::timed::DropBoost::factor(p, chrono::Local::now().naive_local())))
    });
    let drop = |w: &mut World, item_id: u32, group: Option<String>, party: bool, public: bool| {
        let party = party.then(|| owner.and_then(|o| w.pc(o).ok()?.party_id)).flatten();
        add_item_drop(
            w,
            map_id,
            ItemDropArgs { item_id, treasure_group: group, ori: Some(mob), party, public1: public, ..Default::default() },
        );
    };
    let c = cfg();
    let spawn_delay = spawn_of(w, mob).map_or(0, |s| s.spawn_delay_ms);
    if c.active_special_loot {
        if data.mob_type.name().contains("BOSS") && spawn_delay >= 1_800_000 {
            if w.rnd(0, 10000) <= c.boss_special_loot_rate {
                for _ in 0..c.boss_special_loot_num {
                    drop(w, c.boss_special_loot_id, None, false, false);
                }
            }
        } else if w.rnd(0, 10000) <= c.nomal_mob_special_loot_rate && spawn_delay != 0 {
            for _ in 0..c.nomal_mob_special_loot_num {
                drop(w, c.nomal_mob_special_loot_id, None, false, false);
            }
        }
    }
    let _ = w.rnd(0, 10000);
    let mut stamp = false;
    if let Some(s) = &data.stamp_drop
        && w.rnd(0, 9999) as f32 <= s.rate as f32 * c.calc_stamp_drop_rate(pc_args.map(|(g, l, _)| (g, l)))
    {
        drop(w, s.item_id, None, false, false);
        stamp = true;
    }
    // Knowledge special drops need a quest-state check and are not rolled
    let special = false;
    let global = c.calc_global_drop_rate(pc_args);
    if (!stamp && !special) || c.multiple_drop {
        let total: i32 = data.drop_items.iter().map(|d| d.rate).fold(0i32, i32::saturating_add);
        if c.multiple_drop {
            for d in &data.drop_items {
                if d.item_id != 10_000_000 && (w.rnd(1, total) as f32) < d.rate as f32 * global {
                    drop(w, d.item_id, d.treasure_group.clone(), d.party, d.public);
                }
            }
        } else if !data.drop_items.is_empty() {
            // security: the roll count is bounded (a misconfigured rate cannot loop for minutes)
            for _ in 0..(global as i32).clamp(0, 100) {
                let r = w.rnd(1, total);
                let mut base = 0i32;
                for d in &data.drop_items {
                    let max = base.saturating_add(d.rate);
                    if r >= base && r < max {
                        if d.item_id != 10_000_000 {
                            drop(w, d.item_id, d.treasure_group.clone(), d.party, d.public);
                        }
                        break;
                    }
                    base = max;
                }
            }
        }
    }
}

/// Removes the corpse after death (due 5000 ms, period 5000 ms).
struct DeleteCorpse {
    mob: ActorKey,
}

/// The mob outlives its corpse only through a pending Respawn; without one it is dropped for good.
fn delete_corpse(w: &mut World, mob: ActorKey) {
    let Some(k) = current_key(w, mob) else { return };
    if w.actor_rt(k).is_ok_and(|rt| rt.tasks.contains_key("Respawn")) {
        delete_actor(w, k);
    } else {
        drop_actor(w, k);
    }
}

impl MapTask for DeleteCorpse {
    fn name(&self) -> &str {
        "DeleteCorpse"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        if let Some(k) = current_key(w, self.mob)
            && let Ok(rt) = w.actor_rt_mut(k)
        {
            rt.tasks.remove("DeleteCorpse");
        }
        delete_corpse(w, self.mob);
        w.deactivate_task(me);
        Ok(())
    }
}

/// Respawns the mob after its spawn delay (due and period `spawn_delay_ms`).
struct Respawn {
    mob: ActorKey,
}

impl MapTask for Respawn {
    fn name(&self) -> &str {
        "Respawn"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let Some(k) = current_key(w, self.mob) else {
            w.deactivate_task(me);
            return Ok(());
        };
        // a pending DeleteCorpse runs first, so it cannot delete the respawned mob
        if w.actor_rt_mut(k).ok().and_then(|rt| rt.tasks.remove("DeleteCorpse")).inspect(|&t| w.deactivate_task(t)).is_some() {
            delete_corpse(w, k);
        }
        let Some(spawn) = spawn_of(w, k) else { return Ok(()) };
        let Some(a) = w.resolve(k) else { return Ok(()) };
        let Some(info) = w.maps.get(&a.actor.map_id).map(|m| m.info) else { return Ok(()) };
        let map_id = a.actor.map_id;
        let boss = a.actor.as_mob().and_then(|m| m.base_data.as_ref()).map(|b| {
            (skill::is_boss_mob(b.mob_type.name()), b.stamp_drop.as_ref().is_some_and(|s| s.item_id != 0))
        });
        let is_boss = boss.is_some_and(|b| b.0);
        // intentional: the boss period only delays a retry after a failed placement
        let retry = boss.is_some_and(|b| b.0 && b.1).then(|| w.rnd(3_600_000, 5_400_000));
        let ox = i32::from(pos_x16to8(spawn.x_ori, info.width));
        let oy = i32::from(pos_y16to8(spawn.y_ori, info.height));
        let mut r = i32::from(spawn.move_range) / 100;
        if is_boss {
            r *= 2;
        }
        let (mut x, mut y) = roll_cell(w, info, ox, oy, r);
        let mut counter = 0;
        while !walkable(info, x, y) {
            if counter > 1000 {
                if let Some(ms) = retry {
                    // the retry is a new task period, so nothing waits under the world lock
                    w.set_task_period(me, ms);
                }
                return Ok(());
            }
            (x, y) = roll_cell(w, info, ox, oy, r);
            counter += 1;
        }
        let dir = w.rnd(0, 7) as u16;
        let (nx, ny) = (pos_x8to16(x, info.width), pos_y8to16(y, info.height));
        if let Ok(a) = w.actor_mut(k) {
            a.buff.clear();
            a.dir = dir;
            a.x = nx;
            a.y = ny;
        }
        if let Some(st) = (hooks().ai.state_mut)(w, k) {
            st.x_spawn = nx;
            st.y_spawn = ny;
        }
        if let Some(s) = w.actor_rt_mut(k).ok().and_then(|rt| rt.combat.spawn.as_mut()) {
            s.x_spawn = nx;
            s.y_spawn = ny;
        }
        register_actor(w, k, map_id);
        let Some(k) = current_key(w, k) else { return Ok(()) };
        if let Ok(a) = w.actor_mut(k) {
            a.hp = a.max_hp;
            a.mp = a.max_mp;
            a.sp = a.max_sp;
            a.invisible = false;
        }
        on_actor_visibility_change(w, k);
        send_visible_actors_to_actor(w, k);
        if let Ok(rt) = w.actor_rt_mut(k) {
            rt.tasks.remove("Respawn");
        }
        (hooks().ai.start)(w, k);
        w.deactivate_task(me);
        Ok(())
    }
}

// ---- recovery ----

/// Starts MobRecover once for a boss whose HP/MP/SP changed.
pub fn on_hpmpsp_update(w: &mut World, mob: ActorKey) {
    let boss = w
        .resolve(mob)
        .and_then(|a| a.actor.as_mob()?.base_data.as_ref().map(|b| skill::is_boss_mob(b.mob_type.name())));
    if boss == Some(true) {
        w.add_task(mob, "MobRecover", Box::new(MobRecover { mob, count: 0 }), 1000, 1000);
    }
}

/// Boss regeneration while it has no hate (due 1000 ms, period 1000 ms); a deactivated one keeps its key until death.
struct MobRecover {
    mob: ActorKey,
    count: u8,
}

impl MapTask for MobRecover {
    fn name(&self) -> &str {
        "MobRecover"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let Some(k) = current_key(w, self.mob) else {
            w.deactivate_task(me);
            return Ok(());
        };
        if (hooks().ai.state)(w, k).is_some_and(|s| !s.hate.is_empty()) {
            return Ok(());
        }
        let Ok(a) = w.actor_mut(k) else { return Ok(()) };
        let res = a.as_mob().and_then(|m| m.base_data.as_ref()).map_or(0, |b| b.resilience);
        a.hp = a.hp.wrapping_add(res as u32);
        // intentional: the full-HP count resets on overflow, so with resilience > 0 MobRecover never stops
        if a.hp > a.max_hp {
            a.hp = a.max_hp;
            self.count = 0;
        }
        if a.hp == a.max_hp {
            self.count = self.count.saturating_add(1);
        }
        if self.count >= 100 {
            // remove the key as well, so a boss healed to full can regenerate again later
            if !w.remove_task(k, "MobRecover") {
                w.deactivate_task(me);
            }
        }
        Ok(())
    }
}

// ---- mob swing ----

/// The mob swing task (due 0, period `mob_attack_period`). Created by the AI attack command.
pub struct MobAttack {
    pub mob: ActorKey,
    pub target: ActorKey,
}

/// The swing period: MOB/PET read the base data `aspd`, SKILL actors none, SHADOW/GOLEM/PC the status `aspd`.
pub fn mob_attack_period(w: &World, mob: ActorKey) -> i32 {
    use lumeris_db::global::ActorType;
    let Some(a) = w.resolve(mob) else { return 2000 };
    let st = &a.actor.status;
    let base = match a.actor.actor_type() {
        ActorType::Mob | ActorType::Pet => a.actor.as_mob().and_then(|m| m.base_data.as_ref()).map_or(0, |b| i32::from(b.aspd)),
        ActorType::Shadow | ActorType::Golem | ActorType::Pc => i32::from(st.aspd),
        _ => 0,
    };
    let aspd = base + i32::from(st.aspd_skill);
    let two_handed = a.actor.as_pc().is_some_and(|pc| {
        pc.inventory
            .equipment(lumeris_db::item::EquipSlot::RightHand)
            .is_some_and(|i| i.base_data(&gd().items.items).double_hand)
    });
    calc::mob_attack_delay(aspd, two_handed, st.aspd_skill_perc) as i32
}

impl MapTask for MobAttack {
    fn name(&self) -> &str {
        "MobAttack"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let m = current_key(w, self.mob);
        // the AI attack command retargets the running task through `attack_target`
        let target = m.and_then(|m| (hooks().ai.state)(w, m)?.attack_target).unwrap_or(self.target);
        let (Some(m), Some(d)) = (m, current_key(w, target)) else {
            w.deactivate_task(me);
            return Ok(());
        };
        if !(hooks().ai.can_attack)(w, m) {
            return Ok(());
        }
        let in_hate = (hooks().ai.state)(w, m).is_some_and(|s| s.hate.contains_key(&d.id));
        let dead = |w: &World, k| w.resolve(k).is_none_or(|a| a.actor.hp == 0);
        let cast = w.actor_rt(m).is_ok_and(|rt| rt.tasks.contains_key("AutoCast"));
        let drop_target = |w: &mut World| {
            if let Some(st) = (hooks().ai.state_mut)(w, m) {
                st.hate.remove(&d.id);
            }
            w.deactivate_task(me);
        };
        if dead(w, m) || dead(w, d) || !in_hate || cast {
            drop_target(w);
            return Ok(());
        }
        // a pet never swings at its owner; a slave never at its master or a fellow slave
        if matches!(w.resolve(m).map(|a| &a.actor), Some(Actor::Pet(p)) if p.owner_pc.is_some_and(|o| o.id == d.id)) {
            w.deactivate_task(me);
            return Ok(());
        }
        let master = |w: &World, k| (hooks().ai.state)(w, k).and_then(|s| s.master).map(|k: ActorKey| k.id);
        if let Some(ms) = master(w, m)
            && (d.id == ms || (w.resolve(d).is_some_and(|a| matches!(&a.actor, Actor::Mob(m) if !m.another)) && master(w, d) == Some(ms)))
        {
            return Ok(());
        }
        if w.pc(d).is_ok() && (additions::has(w, d, "Hiding") || additions::has(w, d, "Cloaking")) {
            drop_target(w);
            return Ok(());
        }
        let mut arg = SkillArg::default();
        skill::attack(w, m, d, &mut arg, 1.0);
        let partner = w.pc(d).ok().and_then(|p| p.partner);
        let ev = MapEventArgs::Skill(Box::new(arg));
        broadcast(w, EventType::Attack, Some(&ev), m, true);
        // the partner is notified after the ATTACK broadcast
        if let (Some(p), MapEventArgs::Skill(arg)) = (partner, &ev) {
            crate::partner::partner_on_attacked_master(w, p, m, arg);
        }
        let period = mob_attack_period(w, m);
        w.set_task_period(me, period);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_xml() {
        let x = br#"<Spawns><spawn rate="50"><id>10000000</id><map>10023000</map><x>10</x><y>11</y><amount>2</amount><range>3</range><delay>5</delay></spawn><Spawn><id>x</id></Spawn><spawn><id>1</id></spawn></Spawns>"#;
        let d = parse_spawns(x, 0);
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].mob_id, d[0].map, d[0].x, d[0].y, d[0].amount, d[0].range, d[0].delay, d[0].rate), (10000000, 10023000, 10, 11, 2, 3, 5, 50));
    }

    /// A mob with Rebone revives at full HP as an undead Zombie and keeps no corpse task.
    #[test]
    fn rebone_revives_as_zombie() {
        let mut t = crate::testkit::TestWorld::new();
        let mut a = Actor::Mob(Box::default());
        (a.map_id, a.x, a.y, a.hp, a.max_hp) = (crate::testkit::FIXTURE_MAP, 10050, 10050, 0, 500);
        let k = insert_actor(&mut t.w, a, HandlerKind::Mob);
        register_actor(&mut t.w, k, crate::testkit::FIXTURE_MAP);
        let k = current_key(&t.w, k).expect("mob");
        additions::apply(&mut t.w, k, additions::concrete::other_addition(None, "Rebone", 60000));
        on_die_with(&mut t.w, k, true);
        let m = t.w.actor(k).expect("mob");
        assert_eq!((m.hp, m.buff.test(BuffFlag::Dead), m.status.undead), (500, false, true));
        assert!(additions::has(&t.w, k, "Zombie") && !additions::has(&t.w, k, "Rebone"));
        assert!(!t.w.actor_rt(k).expect("rt").tasks.contains_key("DeleteCorpse"));
    }
}
