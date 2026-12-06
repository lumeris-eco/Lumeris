//! Ground items. Handlers 0x07D0/0x07E4 live in the item module.

use lumeris_db::actor::{Actor, ActorItem};
use lumeris_db::data::gd;
use lumeris_db::global::{ActorType, pos_x16to8, pos_y16to8};
use lumeris_db::ids::{ActorKey, PartyId};
use lumeris_db::item::Item;

use crate::events::{EffectArg, EventType, MapEventArgs};
use crate::hooks::hooks;
use crate::world::actors::{current_key, insert_actor, register_actor};
use crate::world::broadcast::broadcast;
use crate::world::spatial::get_actors_area;
use crate::world::tasks::DeleteItem;
use crate::world::visibility::on_actor_visibility_change;
use crate::world::{HandlerKind, World};

/// Arguments of [`add_item_drop`]; see `Default` for the defaults.
#[derive(Debug, Clone)]
pub struct ItemDropArgs {
    pub item_id: u32,
    pub treasure_group: Option<String>,
    pub ori: Option<ActorKey>,
    pub party: Option<PartyId>,
    pub public1: bool,
    pub public20: bool,
    pub count: u16,
    pub min_count: u16,
    pub max_count: u16,
    pub rate: i32,
    pub roll: bool,
    pub pict_id: u32,
}

impl Default for ItemDropArgs {
    fn default() -> Self {
        Self {
            item_id: 0,
            treasure_group: None,
            ori: None,
            party: None,
            public1: false,
            public20: false,
            count: 1,
            min_count: 0,
            max_count: 0,
            rate: 10000,
            roll: false,
            pict_id: 0,
        }
    }
}

/// Drops an item (or a treasure group pick) from `ori` on `map_id`. `party.is_some()` marks a party drop.
pub fn add_item_drop(w: &mut World, map_id: u32, args: ItemDropArgs) {
    let Some(ori) = args.ori else { return };
    let Some((ori_ty, ori_map, ori_max_hp, mx, my, h)) = w.resolve(ori).map(|a| {
        (
            a.actor.actor_type(),
            a.actor.map_id,
            a.actor.max_hp,
            a.actor.x,
            a.actor.y,
            a.rt.handler,
        )
    }) else {
        return;
    };
    if ori_ty != ActorType::Mob || h != HandlerKind::Mob {
        return;
    }
    // intentional, client-visible: no drop at all unless the first attacker is a PC
    let Some(owner) = (hooks().ai.first_attacker)(w, ori).filter(|&o| w.pc(o).is_ok()) else {
        return;
    };
    let party = args.party.is_some();
    let owner_party = w.pc(owner).ok().and_then(|p| p.party_id);
    let mut owners: Vec<ActorKey> = Vec::new();
    if let (Some(pid), true) = (owner_party, party) {
        for k in party_members_on(w, pid, ori_map) {
            if args.rate == 10000 || w.rnd(0, 10000) <= args.rate {
                owners.push(k);
            }
        }
    } else if args.public20 || args.public1 {
        let limit = ori_max_hp as f32 * 0.2;
        for k in get_actors_area(w, ori, 3000, false, true) {
            let Some(id) = w.resolve(k).map(|a| a.actor.actor_id) else {
                continue;
            };
            let Some(d) = (hooks().ai.damage_by)(w, ori, id) else {
                continue;
            };
            let hit = if args.public20 {
                d as f32 > limit
            } else {
                d >= 1 && (d as f32) < limit
            };
            if hit && !owners.contains(&k) {
                owners.push(k);
            }
        }
    } else {
        owners.push(owner);
    }
    let info = w.maps.get(&map_id).map(|m| m.info);
    let effect = |id| {
        let (x, y) = info.map_or((0, 0), |i| {
            (pos_x16to8(mx, i.width), pos_y16to8(my, i.height))
        });
        MapEventArgs::Effect(EffectArg {
            actor_id: 0xFFFF_FFFF,
            effect_id: id,
            x,
            y,
            one_time: false,
            height: 0xFFFF,
        })
    };
    if args.public1 || args.public20 || party {
        let direct = args.public1 || args.public20;
        for k in owners {
            if w.pc(k).is_err() {
                continue;
            }
            if direct && multi_boxing(w, k) {
                if let Some(sid) = w.session_of(k) {
                    crate::social::chat::send_system_text(
                        w,
                        sid,
                        "System detected possible multi-boxing, you cannot receive field BOSS rewards.",
                    );
                }
                continue;
            }
            let mut item = gd().items.items.new_item(args.item_id, true);
            item.stack = args.count;
            broadcast(w, EventType::ShowEffect, Some(&effect(7116)), ori, false);
            broadcast(w, EventType::ShowEffect, Some(&effect(7115)), ori, false);
            crate::item::add_item(w, k, item, true, false);
        }
        return;
    }
    for k in owners {
        let Some(item) = ground_item(w, &args) else {
            return;
        };
        let mut a = ActorItem::new(item, &gd().items.items);
        a.roll = args.roll;
        a.owner = Some(k);
        if let Ok(pc) = w.pc(k) {
            a.owner_char = Some(pc.char_id);
            a.owner_party = pc.party_id;
        }
        a.party = party;
        a.map_id = map_id;
        a.x = mx;
        a.y = my;
        let key = insert_actor(w, Actor::Item(Box::new(a)), HandlerKind::Item);
        drop_on_map(w, key, map_id);
    }
}

/// The item of one ground drop; `None` means no item and stops the whole drop call.
fn ground_item(w: &mut World, args: &ItemDropArgs) -> Option<Item> {
    let mut item = None;
    if args.item_id != 0 {
        let mut i = gd().items.items.new_item(args.item_id, true);
        i.stack = if args.min_count == 0 && args.max_count == 0 {
            args.count
        } else {
            w.rnd(i32::from(args.min_count), i32::from(args.max_count)) as u16
        };
        if args.item_id == 10020758 {
            i.pict_id = args.pict_id;
        }
        item = Some(i);
    }
    if let Some(g) = &args.treasure_group {
        item = match gd().treasure.get(g) {
            Some(_) => {
                let r = treasure_draw(w, g);
                let pick = gd().treasure.pick(g, r)?;
                let mut i = gd().items.items.new_item(pick.id, true);
                i.stack = pick.count as u16;
                Some(i)
            }
            None => Some(gd().items.items.new_item(args.item_id, true)),
        };
    }
    item
}

/// The one RNG draw of a random treasure pick (only when the group exists), taken as `0..total_rate` for
/// `TreasureDb::pick`, so every entry is picked with exactly its weight.
pub fn treasure_draw(w: &mut World, group: &str) -> u32 {
    let Some(total) = gd().treasure.get(group).map(|g| g.total_rate.max(0)) else { return 0 };
    u32::try_from(w.rnd(0, total - 1)).unwrap_or(0)
}

/// Registers a ground item, shows it and starts its 60 s despawn. Returns the new key.
pub fn drop_on_map(w: &mut World, item: ActorKey, map_id: u32) -> Option<ActorKey> {
    register_actor(w, item, map_id);
    let k = current_key(w, item)?;
    w.actor_mut(k).ok()?.invisible = false;
    on_actor_visibility_change(w, k);
    w.add_task(
        k,
        "DeleteItem",
        Box::new(DeleteItem { item: k }),
        60000,
        60000,
    );
    Some(k)
}

/// Online members of a party on a map, in party member order.
fn party_members_on(w: &World, party: PartyId, map_id: u32) -> Vec<ActorKey> {
    let members = crate::social::party::members_online(w, party).map_or_else(Vec::new, |m| m.0);
    members.into_iter().filter(|&k| w.pc(k).is_ok_and(|p| p.map_id == map_id)).collect()
}

/// The multi-boxing check of the field boss reward: true when another online session shares this account's MAC
/// address (GM level 20 and up is exempt).
fn multi_boxing(w: &World, k: ActorKey) -> bool {
    let Some(acc) = w
        .session_of(k)
        .and_then(|s| w.sessions.get(&s))
        .and_then(|s| s.account.as_ref())
    else {
        return false;
    };
    if acc.gm_level >= 20 {
        return false;
    }
    let same = w
        .online_players()
        .filter(|s| {
            w.sessions
                .get(s)
                .and_then(|x| x.account.as_ref())
                .is_some_and(|a| a.mac_address == acc.mac_address)
        })
        .count();
    same > 1
}

/// The ownership rule of the item pickup request: `Some(-10)` while `picker` may not take the ground item yet. Used by
/// the item module's handler.
pub fn pickup_error(w: &World, item: ActorKey, picker: ActorKey) -> Option<i8> {
    let Some(Actor::Item(a)) = w.resolve(item).map(|m| &m.actor) else {
        return None;
    };
    let picker_char = w.pc(picker).ok()?.char_id;
    a.owner_char.filter(|&c| c != picker_char)?;
    if a.roll {
        return None;
    }
    let age = chrono::Local::now().naive_local() - a.create_time;
    // the owner's current party counts; the drop-time snapshot only stands in for an owner gone offline
    let owner_party = a
        .owner_char
        .and_then(|c| w.pc_by_char.get(&c))
        .and_then(|&k| w.pc(k).ok())
        .map_or(a.owner_party, |o| o.party_id);
    let denied = match owner_party {
        Some(p) if !a.party => {
            !crate::social::party::is_member(w, p, picker_char)
                && age < chrono::TimeDelta::minutes(1)
        }
        _ => age < chrono::TimeDelta::seconds(30) || a.party,
    };
    denied.then_some(-10)
}
