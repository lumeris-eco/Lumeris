//! Golem shop and warehouse. The owner edits the session golem (`PartnerSession`) while online; at logout it becomes
//! an `Actor::Golem` carrying a snapshot of the owner's inventory, the stock buyers trade against. The owner settles
//! at the next login (`reclaim_on_login`).

use std::collections::BTreeMap;

use lumeris_db::actor::{Actor, ActorGolem, GolemShopItem, GolemType};
use lumeris_db::data::gd;
use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::item::{ContainerType, Inventory, InventoryDeleteResult, Item, ItemType};
use lumeris_lib::Packet;

use super::items;
use crate::HResult;
use crate::hooks::SpawnAi;
use crate::ids::SessionId;
use crate::packets::partner as pk;
use crate::social::trade::transferable;
use crate::timed::boost::GOLEM_GATHER;
use crate::world::{HandlerKind, World};

fn golem_mut(w: &mut World, sid: SessionId) -> Option<&mut ActorGolem> {
    w.sessions.get_mut(&sid)?.partner.golem.as_mut()
}

/// Handles the golem sell shop window request (0x17E8).
pub fn on_golem_shop_sell(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    // no golem: nothing sent
    let Some(g) = golem_mut(w, sid) else {
        return Ok(());
    };
    let b = pk::golem_sell_setup(&g.title);
    w.send(sid, b);
    Ok(())
}

/// Handles the golem sell shop setup close (0x17EA).
pub fn on_golem_shop_sell_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.send(sid, pk::golem_shop_set(false));
    Ok(())
}

/// Applies a shop setup: keys are the owner's inventory slots; count 0 removes. A missing slot is skipped; lists of
/// different lengths stop at the shortest.
fn setup<'a>(
    shop: &mut BTreeMap<u32, GolemShopItem>,
    s: &pk::ShopSetup,
    item: impl Fn(u32) -> Option<&'a Item>,
    cap: bool,
) {
    for ((&key, &count), &price) in s.ids.iter().zip(&s.counts).zip(&s.prices) {
        if count == 0 {
            shop.remove(&key);
            continue;
        }
        let Some(it) = item(key) else { continue };
        // security: a sell count is capped at the real stack, so nothing the owner does not have is sold
        let count = if cap { count.min(it.stack) } else { count };
        shop.insert(key, GolemShopItem { inventory_id: key, item_id: it.id, count, price });
    }
}

/// security: what a golem may sell or buy is a bag stack (no worn or warehouse slot) that its holder may trade and
/// that is no partner item.
fn sellable(inv: &Inventory, slot: u32, gm: u8, me: Option<CharId>) -> Option<&Item> {
    let bag = matches!(
        inv.get_container_type(slot),
        ContainerType::Body | ContainerType::RightBag | ContainerType::LeftBag | ContainerType::BackBag
    );
    inv.get_item(slot).filter(|i| bag && i.stack > 0 && i.actor_partner_id == 0 && transferable(i, gm, me))
}

fn on_setup(w: &mut World, sid: SessionId, p: &mut Packet, buy: bool) -> HResult {
    let s = pk::parse_shop_setup(p, buy)?;
    let pc = w.session_pc(sid)?;
    let inv = w.pc(pc)?.inventory.clone();
    let (gm, me) = (crate::social::gm_level(w, sid), Some(w.pc(pc)?.char_id));
    let Some(g) = golem_mut(w, sid) else {
        return Ok(());
    };
    if buy {
        setup(&mut g.buy_shop, &s, |key| inv.get_item(key), false);
        g.buy_limit = s.buy_limit;
    } else {
        setup(&mut g.sell_shop, &s, |key| sellable(&inv, key, gm, me), true);
    }
    g.title = s.comment;
    Ok(())
}

/// Handles the golem sell shop setup (0x17EB).
pub fn on_golem_shop_sell_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    on_setup(w, sid, p, false)
}

/// Handles the golem buy shop setup (0x181D).
pub fn on_golem_shop_buy_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    on_setup(w, sid, p, true)
}

/// Handles the golem buy shop window request (0x181A).
pub fn on_golem_shop_buy(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let Some(g) = golem_mut(w, sid) else {
        return Ok(());
    };
    let b = pk::golem_buy_setup(g.buy_limit, &g.title);
    g.buy_shop.clear();
    w.send(sid, b);
    Ok(())
}

/// Handles the golem buy shop setup close (0x181C).
pub fn on_golem_shop_buy_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.send(sid, pk::golem_shop_set(true));
    Ok(())
}

/// Handles the golem warehouse request (0x17F2).
pub fn on_golem_warehouse(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    send_golem_warehouse(w, sid)
}

fn send_golem_warehouse(w: &mut World, sid: SessionId) -> HResult {
    let pc = w.session_pc(sid)?;
    // no golem: nothing sent
    let Some(title) = golem_mut(w, sid).map(|g| g.title.clone()) else {
        return Ok(());
    };
    let p = w.pc(pc)?;
    let mut out = vec![pk::golem_warehouse(p.actor_id.0, &title)];
    out.extend(
        p.inventory
            .get_container(ContainerType::GolemWarehouse)
            .iter()
            .map(|it| pk::golem_warehouse_item(it.slot, it)),
    );
    out.push(pk::golem_warehouse_footer());
    for b in out {
        w.send(sid, b);
    }
    Ok(())
}

/// Handles the golem warehouse title set (0x17F4).
pub fn on_golem_warehouse_set(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let title = pk::parse_warehouse_set(p)?;
    if let Some(g) = golem_mut(w, sid) {
        g.title = title;
    }
    Ok(())
}

/// Handles taking an item out of the golem warehouse (0x17F8).
pub fn on_golem_warehouse_get(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (slot, count) = (p.get_u32_at(2)?, p.get_u16_at(6)?);
    let pc = w.session_pc(sid)?;
    let pm = w.pc_mut(pc)?;
    // only the golem warehouse container, and count >= 1
    let Some(it) = pm
        .inventory
        .get_container(ContainerType::GolemWarehouse)
        .iter()
        .find(|i| i.slot == slot)
    else {
        return Ok(());
    };
    if count == 0 || it.stack < count {
        return Ok(());
    }
    let mut one = it.clone();
    one.stack = count;
    // the warehouse removal has no client packet (the window updates itself); security: nothing comes out unless it
    // left the warehouse
    if pm.inventory.delete_item(slot, i32::from(count), items()) == InventoryDeleteResult::Error {
        return Ok(());
    }
    crate::item::add_item(w, pc, one, false, false);
    w.send(sid, pk::golem_warehouse_get());
    Ok(())
}

/// The golem actor of a buyer's packet: same map, `Actor::Golem`.
fn golem_actor(w: &World, buyer: ActorKey, id: u32) -> Option<ActorKey> {
    let map = w.pc(buyer).ok()?.map_id;
    let k = *w
        .maps
        .get(&map)?
        .actors_by_id
        .get(&lumeris_db::ids::ActorId(id))?;
    // security: the buyer must be able to see the golem, not just share its map
    (matches!(w.resolve(k)?.actor, Actor::Golem(_))
        && crate::world::visibility::can_see(w, buyer, k))
    .then_some(k)
}

fn golem_ref(w: &World, k: ActorKey) -> Option<&ActorGolem> {
    match &w.resolve(k)?.actor {
        Actor::Golem(g) => Some(g),
        _ => None,
    }
}

fn golem_ref_mut(w: &mut World, k: ActorKey) -> Option<&mut ActorGolem> {
    match &mut w.resolve_mut(k)?.actor {
        Actor::Golem(g) => Some(g),
        _ => None,
    }
}

/// Handles opening a standing golem's shop (0x17FC).
pub fn on_golem_shop_open(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = p.get_u32_at(2)?;
    let pc = w.session_pc(sid)?;
    // a missing actor: nothing sent
    let Some(k) = golem_actor(w, pc, id) else {
        return Ok(());
    };
    let Some(g) = golem_ref(w, k) else {
        return Ok(());
    };
    let mut out = Vec::new();
    match g.golem_type {
        GolemType::Sell => {
            let inv = w.actor_rt(k)?.partner.owner_inventory.as_deref();
            out.push(pk::golem_shop_open_ok(id));
            out.push(pk::golem_shop_header(id));
            for (&key, e) in &g.sell_shop {
                if let Some(it) = inv.and_then(|i| i.get_item(key)) {
                    out.push(pk::golem_shop_item(key, it, u64::from(e.price), e.count));
                }
            }
            out.push(pk::golem_shop_footer());
        }
        GolemType::Buy => {
            out.push(pk::golem_buy_header(id));
            let rows: Vec<_> = g
                .buy_shop
                .values()
                .map(|e| (e.item_id, e.count, e.price))
                .collect();
            out.push(pk::golem_buy_item(&rows, g.buy_limit));
        }
        _ => {}
    }
    for b in out {
        w.send(sid, b);
    }
    Ok(())
}

/// The golem owner's logged-out actor: every sale moves its real items and gold at once, and the owner gets this
/// inventory and gold back at the next login.
fn owner_of(w: &World, g: &ActorGolem) -> Option<ActorKey> {
    w.pc_by_char.get(&g.owner_pc?).copied()
}

/// Handles a purchase from a sell golem (0x1803). Every entry is validated first (result codes in entry order), then
/// all are applied at once, so nothing is granted before a later failure and gold is taken together with the items.
pub fn on_golem_shop_sell_buy(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (id, rows) = pk::parse_sell_buy(p)?;
    let pc = w.session_pc(sid)?;
    let Some(k) = golem_actor(w, pc, id) else {
        return Ok(());
    };
    let Some(g) = golem_ref(w, k) else {
        return Ok(());
    };
    let Some(owner) = owner_of(w, g) else {
        return Ok(());
    };
    let inv = &w.pc(owner)?.inventory;
    let gold_have = w.pc(pc)?.gold();
    let mut gold: u64 = 0;
    // security: the per-key total across the packet is checked against the shop count (keys are unique)
    let mut plan = Vec::with_capacity(rows.len());
    for &(key, n) in &rows {
        // a key missing from the shop answers -4
        let Some(e) = g.sell_shop.get(&key) else {
            return answer(w, sid, -4);
        };
        // security: the owner's real stack is sold, never a fresh item of the id
        let Some(it) = inv.get_item(key).filter(|i| i.id == e.item_id) else {
            return answer(w, sid, -4);
        };
        if items().get(e.item_id).is_none() {
            return answer(w, sid, -4);
        }
        if n == 0 {
            return answer(w, sid, -2);
        }
        if e.count < n || it.stack < n {
            return answer(w, sid, -5);
        }
        // security: checked u64 sum, no wrap
        gold = gold.saturating_add(u64::from(e.price) * u64::from(n));
        if (gold_have.max(0) as u64) < gold {
            return answer(w, sid, -7);
        }
        let mut one = it.clone();
        one.stack = n;
        plan.push((key, *e, one));
    }
    let Some(g) = golem_ref_mut(w, k) else {
        return Ok(());
    };
    for (key, e, one) in &plan {
        if let Some(s) = g.sell_shop.get_mut(key) {
            s.count -= one.stack;
            if s.count == 0 {
                g.sell_shop.remove(key);
            }
        }
        // security: one record per shop entry, so each price of one item keeps its own record
        let sold = g.sold_item.entry(*key).or_insert(GolemShopItem { count: 0, ..*e });
        sold.count = sold.count.saturating_add(one.stack);
    }
    let empty = g.sell_shop.is_empty();
    let o = w.pc_mut(owner)?;
    for (key, _, one) in &plan {
        o.inventory.delete_item(*key, i32::from(one.stack), items());
    }
    o.set_gold(o.gold() + gold as i64);
    let pm = w.pc_mut(pc)?;
    pm.set_gold(pm.gold() - gold as i64);
    if empty {
        if let Some(a) = w.resolve_mut(k) {
            a.actor.invisible = true;
        }
        crate::world::visibility::on_actor_visibility_change(w, k);
    }
    for (_, _, it) in plan {
        crate::item::add_item(w, pc, it, true, false);
    }
    Ok(())
}
fn answer(w: &mut World, sid: SessionId, r: i32) -> HResult {
    w.send(sid, pk::golem_sell_answer(r));
    Ok(())
}

/// Handles a sale to a buy golem (0x1827); entries apply in packet order until the buy limit is hit.
pub fn on_golem_shop_buy_sell(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (id, rows) = pk::parse_buy_sell(p)?;
    let pc = w.session_pc(sid)?;
    // a missing actor returns
    let Some(k) = golem_actor(w, pc, id) else {
        return Ok(());
    };
    let Some(owner) = golem_ref(w, k).and_then(|g| owner_of(w, g)) else {
        return Ok(());
    };
    let (gm, me) = (crate::social::gm_level(w, sid), Some(w.pc(pc)?.char_id));
    let mut gold: u32 = 0;
    for (slot, n) in rows {
        let Some(item) = sellable(&w.pc(pc)?.inventory, slot, gm, me).cloned() else {
            continue;
        };
        let stack = item.stack;
        if n == 0 || stack < n {
            continue;
        }
        let Some(g) = golem_ref(w, k) else {
            return Ok(());
        };
        // an item the golem does not want is skipped
        let Some((key, e)) = g
            .buy_shop
            .iter()
            .find(|(_, e)| e.item_id == item.id)
            .map(|(&k, e)| (k, *e))
        else {
            continue;
        };
        // more than wanted is skipped, so the u16 count cannot wrap
        if n > e.count {
            continue;
        }
        let Some(sum) = gold.checked_add(e.price.saturating_mul(u32::from(n))) else {
            w.send(sid, pk::golem_hock_failed());
            break;
        };
        // security: the owner pays each sale at once and only with gold it has
        let cost = i64::from(e.price) * i64::from(n);
        if g.buy_limit < sum || w.pc(owner)?.gold() < cost {
            w.send(sid, pk::golem_hock_failed());
            break;
        }
        // security: pay only for what really left the inventory (a failed delete would mint gold)
        if crate::item::delete_item(w, pc, slot, n, true) != n {
            break;
        }
        gold = sum;
        // security: the seller's real item (with its state) goes to the owner
        let mut one = item;
        one.stack = n;
        let o = w.pc_mut(owner)?;
        let _ = o.inventory.add_item(ContainerType::Body, one, items());
        o.set_gold(o.gold() - cost);
        let Some(g) = golem_ref_mut(w, k) else {
            return Ok(());
        };
        if let Some(b) = g.buy_shop.get_mut(&key) {
            b.count -= n;
            if b.count == 0 {
                g.buy_shop.remove(&key);
            }
        }
        // security: one record per shop entry, keeping each entry's price
        let bought = g.bought_item.entry(key).or_insert(GolemShopItem { count: 0, ..e });
        bought.count = bought.count.saturating_add(n);
    }
    if let Some(g) = golem_ref_mut(w, k) {
        g.buy_limit -= gold;
    }
    let pm = w.pc_mut(pc)?;
    let v = pm.gold().saturating_add(i64::from(gold));
    pm.set_gold(v);
    Ok(())
}

/// Golem item use: the item becomes the session golem, then the script event 0xFFFFFF33 configures it.
pub fn golem_item_use(w: &mut World, sid: SessionId, item: Item) {
    if item.base_data(items()).item_type != ItemType::GOLEM {
        return;
    }
    let Ok(s) = w.session_mut(sid) else { return };
    s.partner.golem.get_or_insert_with(ActorGolem::default).item = Some(item);
    crate::script::event_activate(w, sid, 0xFFFF_FF33);
}

/// Places the session golem in the world at logout.
pub(crate) fn place_golem(w: &mut World, sid: SessionId, pc: ActorKey) {
    let Some(mut g) = w
        .sessions
        .get_mut(&sid)
        .and_then(|s| s.partner.golem.take())
    else {
        return;
    };
    let Ok(p) = w.pc(pc) else { return };
    let (map, x, y, dir, char_id, gold) = (p.map_id, p.x, p.y, p.dir, p.char_id, p.gold());
    let inv = Box::new(p.inventory.clone());
    let gm = crate::social::gm_level(w, sid);
    // security: every sell entry is clamped to the owner's real stack, so buyers never get items made from nothing
    g.sell_shop.retain(|&key, e| {
        let Some(it) = sellable(&inv, key, gm, Some(char_id)).filter(|i| i.id == e.item_id) else {
            return false;
        };
        e.count = e.count.min(it.stack);
        e.count > 0
    });
    // records of an earlier stand were already handed over at login (sent from a copy)
    g.sold_item.clear();
    g.bought_item.clear();
    let pict = g
        .item
        .as_ref()
        .and_then(|i| gd().marionettes.get(i.base_data(items()).marionette_id))
        .map(|m| m.pict_id);
    let Some(pict) = pict else {
        // without a golem model the owner logs out plainly instead of staying in the world
        if let Ok(s) = w.session_mut(sid) {
            s.golem_logout = false;
        }
        return;
    };
    g.base.pict_id = pict;
    (g.base.map_id, g.base.x, g.base.y, g.base.dir) = (map, x, y, dir);
    g.owner_pc = Some(char_id);
    if i64::from(g.buy_limit) > gold {
        g.buy_limit = gold.max(0) as u32;
    }
    if let Some(it) = g.item.as_mut() {
        it.durability = it.durability.wrapping_sub(1);
    }
    let gt = g.golem_type;
    let gatherer = is_gatherer(gt);
    let handler = if gatherer { HandlerKind::Mob } else { HandlerKind::Null };
    let k = crate::world::actors::insert_actor(w, Actor::Golem(Box::new(g)), handler);
    if gatherer {
        // intentional: `width * 100` as i16 wraps on maps wider than 327 cells; the value stays on the server
        let width = w.maps.get(&map).map_or(0, |m| m.info.width);
        let ai = SpawnAi {
            x_ori: x,
            y_ori: y,
            x_spawn: x,
            y_spawn: y,
            move_range: (i32::from(width) * 100) as i16,
            ..Default::default()
        };
        (crate::hooks::hooks().ai.init_spawned)(w, k, ai);
    }
    if !crate::world::actors::register_actor(w, k, map) {
        crate::world::actors::drop_actor(w, k);
        return;
    }
    let Some(k) = crate::world::actors::current_key(w, k) else {
        return;
    };
    if let Ok(rt) = w.actor_rt_mut(k) {
        rt.partner.owner_inventory = Some(inv);
    }
    if gatherer {
        // AI mode 0 at the owner's position
        (crate::hooks::hooks().ai.start)(w, k);
        if gt != GolemType::Buy {
            super::tasks::start_golem_task(w, k);
        }
    }
    if let Some(a) = w.resolve_mut(k) {
        a.actor.invisible = false;
    }
    if let Ok(p) = w.pc_mut(pc) {
        p.golem_id = Some(k.id);
    }
    crate::world::visibility::on_actor_visibility_change(w, k);
}

/// Script call: opens a sell golem's listing built from item data, not the owner's items.
pub fn open_golem_sell(w: &mut World, sid: SessionId, golem: ActorKey) {
    let Some(g) = golem_ref(w, golem) else { return };
    let id = golem.id.0;
    let mut out = vec![pk::golem_shop_open_ok(id), pk::golem_shop_header(id)];
    for (&key, e) in &g.sell_shop {
        out.push(pk::golem_shop_item(
            key,
            &items().new_item(e.item_id, true),
            u64::from(e.price),
            e.count,
        ));
    }
    out.push(pk::golem_shop_footer());
    for b in out {
        w.send(sid, b);
    }
}

/// Script call: opens a buy golem's listing.
pub fn open_golem_buy(w: &mut World, sid: SessionId, golem: ActorKey) {
    let Some(g) = golem_ref(w, golem) else { return };
    let rows: Vec<_> = g
        .buy_shop
        .values()
        .map(|e| (e.item_id, e.count, e.price))
        .collect();
    let b = [
        pk::golem_buy_header(golem.id.0),
        pk::golem_buy_item(&rows, g.buy_limit),
    ];
    for x in b {
        w.send(sid, x);
    }
}

/// Script call: sets the session golem's type and answers with `golem_set_type`. A gather type needs an active Golem
/// Gathering Permission: without one the type stays, the answer carries the kept type and the call returns false.
pub fn set_golem_type(w: &mut World, sid: SessionId, t: GolemType, now: chrono::NaiveDateTime) -> bool {
    let pc = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok());
    let permitted = !is_gatherer(t) || pc.is_some_and(|pc| GOLEM_GATHER.is_active(pc, now));
    let Some(g) = golem_mut(w, sid) else {
        w.send(sid, pk::golem_set_type(t as u8));
        return permitted;
    };
    if permitted {
        g.golem_type = t;
    }
    let kept = g.golem_type;
    w.send(sid, pk::golem_set_type(kept as u8));
    permitted
}

/// Golem hand-over at login: the sales already moved the logged-out owner actor's items and gold, so the freshly
/// loaded `pc` takes that inventory (keeping its own account warehouse) and gold; the standing golem and the owner
/// actor are removed and the golem becomes the session golem, whose results go out at map-loaded
/// (`send_login_results`).
pub fn reclaim_on_login(w: &mut World, sid: SessionId, pc: &mut lumeris_db::actor::ActorPc) {
    let Some(&old) = w.pc_by_char.get(&pc.char_id) else { return };
    // the actor kept by a golem logout still names its closed session
    if w.session_of(old).is_some_and(|o| w.sessions.contains_key(&o)) {
        return;
    }
    let Some((map, gid)) = w.pc(old).ok().and_then(|p| Some((p.map_id, p.golem_id?))) else { return };
    let Some(gk) = w.maps.get(&map).and_then(|m| m.get_actor(gid)) else { return };
    let Some(mut g) = golem_ref(w, gk).filter(|g| g.owner_pc == Some(pc.char_id)).cloned() else { return };
    let Ok(o) = w.pc_mut(old) else { return };
    let mut inv = std::mem::take(&mut o.inventory);
    inv.swap_ware(&mut pc.inventory);
    pc.inventory = inv;
    pc.set_gold(o.gold());
    pc.golem_id = None;
    let rows = |m: &BTreeMap<u32, GolemShopItem>| m.values().map(|e| (e.item_id, e.count, e.price)).collect::<Vec<_>>();
    let results = match g.golem_type {
        GolemType::Sell => vec![pk::golem_shop_result(false, &rows(&g.sold_item))],
        GolemType::Buy => vec![pk::golem_shop_result(true, &rows(&g.bought_item))],
        _ => Vec::new(),
    };
    // security: the records are spent here; a later stand of this golem starts without them
    g.sold_item.clear();
    g.bought_item.clear();
    crate::world::actors::drop_actor(w, gk);
    crate::world::actors::drop_actor(w, old);
    if let Ok(s) = w.session_mut(sid) {
        s.partner.golem = Some(g);
        s.partner.golem_results = Some(results);
    }
}

/// Sends the hand-over results, then clears the shop lists.
pub fn send_login_results(w: &mut World, sid: SessionId, results: Vec<Vec<u8>>) {
    let mut gatherer = false;
    if let Some(g) = w.session_mut(sid).ok().and_then(|s| s.partner.golem.as_mut()) {
        g.sell_shop.clear();
        g.buy_shop.clear();
        gatherer = is_gatherer(g.golem_type);
    }
    for b in results {
        w.send(sid, b);
    }
    if gatherer {
        let _ = send_golem_warehouse(w, sid);
    }
}

/// `GolemType::Plant..=Strange`: the golems that gather and run a mob AI while standing.
pub(crate) fn is_gatherer(t: GolemType) -> bool {
    (GolemType::Plant as u8..=GolemType::Strange as u8).contains(&(t as u8))
}
