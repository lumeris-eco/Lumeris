//! Map instances and the map registry.

use lumeris_db::actor::Actor;
use lumeris_db::data::gd;
use lumeris_db::global::{ActorType, pos_x8to16, pos_y8to16};
use lumeris_db::ids::{ActorKey, CharId, RingId};
use lumeris_db::persist::{CharSave, SaveScope};
use lumeris_lib::Packet;

use crate::combat::additions::clear_task_addition;
use crate::db_writer::DbJob;
use crate::hooks::hooks;
use crate::world::World;
use crate::world::actors::{delete_actor, delete_from, drop_actor};
use crate::world::map::{Map, MapInstance};
use crate::world::map_change::transfer;


/// Who created an instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceCreator {
    Pc(ActorKey),
    Ring(RingId),
}

/// Every hosted id with a `MapInfo` gets a `Map`; the others stay listed.
pub fn load_maps(w: &mut World, hosted: &[u32]) {
    for &id in hosted {
        w.hosted_maps.push(id);
        match gd().maps.get(id) {
            Some(info) => {
                add_map(w, Map::new(info));
            }
            None => tracing::warn!("Cannot load map {id}"),
        }
    }
}

/// Registers `m` and its AI runner; false when the id is already hosted.
pub fn add_map(w: &mut World, m: Map) -> bool {
    if w.maps.contains_key(&m.id) {
        return false;
    }
    let id = m.id;
    w.maps.insert(id, m);
    (hooks().ai.ensure_runner)(w, id);
    true
}

/// Creates an instance of `template`. Returns the new map id, 0 on failure.
#[allow(clippy::too_many_arguments)]
// intentional: callers without their own auto_dispose/resurrection_limit/returnori pass the defaults
pub fn create_map_instance(
    w: &mut World,
    creator: InstanceCreator,
    template: u32,
    exit_map: u32,
    exit_x: u8,
    exit_y: u8,
    auto_dispose: bool,
    resurrection_limit: u32,
    returnori: bool,
) -> u32 {
    let Some(info) = w.maps.get(&template).map(|m| m.info) else {
        return 0;
    };
    let k = template % 1000;
    // an exhausted id space (`template + i` hosted for every i in k+1..999) returns 0
    let Some(id) = (k + 1..999)
        .map(|i| template.wrapping_add(i))
        .find(|c| !w.maps.contains_key(c))
    else {
        return 0;
    };
    let mut map = Map::new(info);
    map.id = id;
    let mut inst = MapInstance {
        exit_map,
        exit_x,
        exit_y,
        auto_dispose,
        resurrection_limit,
        ..Default::default()
    };
    match creator {
        InstanceCreator::Pc(pc) => {
            if let Ok(pc) = w.pc(pc) {
                inst.creator = Some(pc.char_id);
                inst.creator_fg_equips = pc.fgarden.as_ref().map(|g| g.equipments);
            }
            map.returnori = returnori;
            map.ori_id = template;
            // the log line names the creator by char id, which works for an absent creator as well
            tracing::info!("{id} instance creator: {:?}", inst.creator);
        }
        // intentional: ring instances never set `ori_id`
        InstanceCreator::Ring(r) => inst.ring = Some(r),
    }
    map.inst = Some(inst);
    w.hosted_maps.push(id);
    w.maps.insert(id, map);
    (hooks().ai.ensure_runner)(w, id);
    id
}

/// Destroys instance `id` and unregisters it; false when it is not hosted or the teardown refuses.
pub fn delete_map_instance(w: &mut World, id: u32) -> bool {
    let Some(inst) = w.maps.get(&id).map(|m| m.inst.clone().unwrap_or_default()) else {
        return false;
    };
    if !on_destroy(w, id, &inst) {
        return false;
    }
    w.maps.remove(&id);
    (hooks().ai.drop_runner)(w, id);
    if let Some(i) = w.hosted_maps.iter().position(|&x| x == id) {
        w.hosted_maps.remove(i);
    }
    true
}

fn deactivate_tasks(w: &mut World, k: ActorKey) {
    let tasks: Vec<_> = w
        .actor_rt_mut(k)
        .map(|rt| rt.tasks.drain().map(|(_, t)| t).collect())
        .unwrap_or_default();
    for t in tasks {
        w.deactivate_task(t);
    }
}

fn save_offline(w: &mut World, k: ActorKey, scope: SaveScope) {
    if let Ok(pc) = w.pc(k) {
        let mut save = CharSave::capture(pc, scope, &gd().maps);
        // security: account parts are not saved from a sessionless (golem-owner) actor, which holds stale account
        // data; the actor a golem logout keeps still names its closed session
        if w.session_of(k).is_none_or(|s| !w.sessions.contains_key(&s)) {
            save.drop_account_parts();
        }
        w.db.push(DbJob::SaveChar(Box::new(save), None));
    }
}

/// Instance teardown: everything on the map is moved out, saved or deleted. False = refused, nothing touched.
fn on_destroy(w: &mut World, id: u32, inst: &MapInstance) -> bool {
    let all: Vec<ActorKey> = w
        .maps
        .get(&id)
        .map(|m| m.actors_by_id.values().copied().collect())
        .unwrap_or_default();
    let ty = |w: &World, k: ActorKey| w.resolve(k).map(|a| a.actor.actor_type());
    let (mut pcs, mut items, mut golems, mut other) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for &k in &all {
        match ty(w, k) {
            Some(ActorType::Pc) => pcs.push(k),
            Some(ActorType::Item) => items.push(k),
            Some(ActorType::Golem) => golems.push(k),
            Some(_) => other.push(k),
            None => {}
        }
    }
    let possession = |w: &World, k: ActorKey| match w.resolve(k).map(|a| &a.actor) {
        Some(Actor::Item(i)) => i.item.possessioned_actor,
        _ => None,
    };
    let exit = w.maps.get(&inst.exit_map).map(|m| m.info);
    // a missing exit map refuses the teardown before anything is touched
    if exit.is_none() && (!pcs.is_empty() || items.iter().any(|&k| possession(w, k).is_some())) {
        return false;
    }
    (hooks().ai.destroy_map_spawns)(w, id);
    for &k in &all {
        if ty(w, k) == Some(ActorType::Mob) {
            (hooks().ai.remove_ai)(w, k);
            deactivate_tasks(w, k);
        }
    }
    for g in golems {
        // the golem's owner is saved (item info only); an offline owner is not resolvable here and is skipped
        let owner = match w.resolve(g).map(|a| &a.actor) {
            Some(Actor::Golem(x)) => x.owner_pc.and_then(|c| w.pc_by_char.get(&c).copied()),
            _ => None,
        };
        if let Some(o) = owner {
            save_offline(
                w,
                o,
                SaveScope {
                    item_info: true,
                    full_info: false,
                },
            );
        }
    }
    for k in other {
        clear_task_addition(w, k);
        delete_from(w, k, id);
    }
    let (ex, ey) = exit.map_or((0, 0), |i| {
        (
            pos_x8to16(inst.exit_x, i.width),
            pos_y8to16(inst.exit_y, i.height),
        )
    });
    for k in items {
        if let Some(p) = possession(w, k).and_then(|c| w.pc_by_char.get(&c).copied()) {
            possession_out(w, p, inst.exit_map, ex, ey);
            pcs.retain(|&x| x != p);
        }
        if let Ok(a) = w.actor_mut(k) {
            a.set_speed(crate::config::cfg().speed);
        }
        clear_task_addition(w, k);
        delete_from(w, k, id);
        drop_actor(w, k);
    }
    for k in pcs {
        if let Ok(a) = w.actor_mut(k) {
            a.set_speed(crate::config::cfg().speed);
        }
        // forced transfer, so dead PCs leave the vanishing map too
        transfer(w, k, inst.exit_map, ex, ey, false, true);
    }
    true
}

/// The possessing PC of an instance item goes to the exit map.
fn possession_out(w: &mut World, p: ActorKey, exit_map: u32, x: i16, y: i16) {
    let Ok(pc) = w.pc(p) else { return };
    let online = pc.online;
    match w.session_of(p) {
        Some(sid) if online => {
            // possession cancel request 0x177F (5 bytes), possession position NONE (0xFF) at offset 2
            let mut pkt = Packet::from_data(vec![0x17, 0x7F, 0xFF, 0, 0]);
            let _ = crate::partner::possession::on_possession_cancel(w, sid, &mut pkt);
        }
        _ if online => {}
        _ => {
            if let Ok(pc) = w.pc_mut(p) {
                pc.possession_target = 0;
            }
        }
    }
    transfer(w, p, exit_map, x, y, false, false);
    if !online {
        save_offline(
            w,
            p,
            SaveScope {
                item_info: false,
                full_info: false,
            },
        );
        delete_actor(w, p);
        drop_actor(w, p);
    }
}

/// Deletes every auto-dispose instance created by `char_id`, at logout.
pub fn dispose_map_instance_on_logout(w: &mut World, char_id: CharId) {
    let ids: Vec<u32> = w
        .hosted_maps
        .iter()
        .copied()
        .filter(|id| {
            w.maps
                .get(id)
                .and_then(|m| m.inst.as_ref())
                .is_some_and(|i| i.auto_dispose && i.creator == Some(char_id))
        })
        .collect();
    for id in ids {
        delete_map_instance(w, id);
    }
}

/// Whether `map_id` is a hosted instance.
pub fn is_map_instance(w: &World, map_id: u32) -> bool {
    w.maps.get(&map_id).is_some_and(|m| m.inst.is_some())
}

/// The instance creator's flying-garden equipment for the go-to-garden packet (`goto_fg`): live when the creator is
/// online, else the snapshot taken at creation.
pub fn creator_fg_equips(w: &World, map_id: u32) -> Option<[u32; 8]> {
    let inst = w.maps.get(&map_id)?.inst.as_ref()?;
    let live = inst
        .creator
        .and_then(|c| w.pc_by_char.get(&c))
        .and_then(|&k| w.pc(k).ok());
    live.map_or(inst.creator_fg_equips, |pc| {
        pc.fgarden.as_ref().map(|g| g.equipments)
    })
}

impl crate::script::ctx::ScriptCtx {
    /// Script command: creates an instance of `template`; the run's PC is the creator; 0 on failure.
    #[allow(clippy::too_many_arguments)]
    pub fn create_map_instance(
        &mut self,
        template: i32,
        exit_map: u32,
        x: u8,
        y: u8,
        auto_dispose: bool,
        resurrection_limit: u32,
        returnori: bool,
    ) -> Result<i32, crate::script::ScriptError> {
        self.with(|w, h| {
            create_map_instance(
                w,
                InstanceCreator::Pc(h.pc),
                template as u32,
                exit_map,
                x,
                y,
                auto_dispose,
                resurrection_limit,
                returnori,
            ) as i32
        })
    }

    /// Sets the level sync of instance `id` (0 = none); PCs that enter it afterwards get their stats at that level.
    pub fn set_instance_level_sync(&mut self, id: u32, level: u8) -> crate::script::ScriptResult {
        self.with(|w, _| {
            if let Some(i) = w.maps.get_mut(&id).and_then(|m| m.inst.as_mut()) {
                i.level_sync = level;
            }
        })
    }

    /// Script command: deletes instance `id`. Returns false and deletes nothing for a map that is not an instance
    /// or an instance another character created.
    pub fn delete_map_instance(&mut self, id: i32) -> Result<bool, crate::script::ScriptError> {
        self.with(|w, h| {
            // security: a stale or forged id never removes a permanent map or another player's instance
            let me = w.pc(h.pc).ok().map(|p| p.char_id);
            let allowed = u32::try_from(id)
                .ok()
                .and_then(|id| w.maps.get(&id))
                .and_then(|m| m.inst.as_ref())
                .is_some_and(|i| i.creator.is_none() || me.is_none() || i.creator == me);
            allowed && delete_map_instance(w, id as u32)
        })
    }
}
