//! Player shop, equipment view and furniture sit, plus the PC side of the player shop map events.

use lumeris_db::actor::PlayerShopItem;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{InventoryDeleteResult, Item, ItemType};
use lumeris_lib::Packet;

use super::chat::send_system_text;
use super::gm_level;
use crate::HResult;
use crate::events::{EventType, MapEventArgs};
use crate::ids::SessionId;
use crate::packets::social::shop as pk;
use crate::packets::world::item::{item_count_update, item_delete};
use crate::world::World;
use crate::world::broadcast::broadcast;

fn appear(w: &World, a: ActorKey, button: u8) -> Option<Vec<u8>> {
    let pc = w.pc(a).ok()?;
    let title = w.session_of(a).and_then(|s| w.sessions.get(&s)).map_or("", |s| s.player.shop_title.as_str());
    Some(pk::shop_appear(pc.actor_id.0, button, title))
}

/// Renders a player shop change (shop open) to this client.
pub fn on_player_shop_change(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    if let Some(b) = appear(w, a, 1) {
        w.send(sid, b);
    }
}

/// Renders a player shop close to this client.
// intentional: a close raises the change event and then the change-close event, so the client gets both
pub fn on_player_shop_change_close(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    if let Some(b) = appear(w, a, 0) {
        w.send(sid, b);
    }
}

/// A PC on self's map by actor id, and its session.
fn pc_on_my_map(w: &World, sid: SessionId, actor: u32) -> Option<(ActorKey, Option<SessionId>)> {
    let k = super::pc_on_my_map(w, sid, actor)?;
    Some((k, w.session_of(k)))
}

/// Handles opening another player's shop (0x1900); a fictitious PC starts its event instead.
pub fn on_player_shop_open(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let actor = p.get_u32_at(2)?;
    let Some((tk, ts)) = pc_on_my_map(w, sid, actor) else { return Ok(()) };
    let k = w.session_pc(sid)?;
    if w.pc(tk)?.fictitious {
        let ev = w.pc(tk)?.t_int["VirtualPlayerEventID"] as u32;
        w.pc_mut(k)?.t_int["TriggeredVirtualPlayerID"] = actor as i32;
        crate::script::event_activate(w, sid, ev);
        return Ok(());
    }
    // the English strings have no shop-open text, so the message is skipped when it is missing
    if let (Some(ts), Some(tpl)) = (ts, crate::l10n::strings().shop_open) {
        let name = w.pc(k)?.name.clone();
        if let Some(t) = crate::l10n::fmt_net(tpl, &[&name]) {
            send_system_text(w, ts, &t);
        }
    }
    let t = w.pc(tk)?;
    let mut out = vec![pk::shop_header2(actor), pk::shop_header(actor)];
    let mut seen = Vec::new();
    for (&slot, e) in t.player_shop_list.iter() {
        if let Some(item) = t.inventory.get_item(slot) {
            out.push(pk::shop_item(slot, item, e.price, e.count));
            seen.push((slot, e.price, item.clone()));
        }
    }
    out.push(pk::shop_footer());
    w.session_mut(sid)?.player.shop_seen = Some((tk, seen));
    for b in out {
        w.send(sid, b);
    }
    Ok(())
}

/// Handles the shop setup (0x190D): lists the items, then the shop change part of the same packet.
pub fn on_player_set_shop_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let comment = pk::parse_setup_comment(p)?;
    let (ids, counts, prices) = pk::parse_setup_lists(p)?;
    let k = w.session_pc(sid)?;
    if comment.is_empty() {
        send_system_text(w, sid, "Please enter a shop name");
    } else {
        setup(w, sid, k, &comment, &ids, &counts, &prices)?;
    }
    // the shop change part of the same packet: title, change broadcast, close broadcast for a closed shop
    w.session_mut(sid)?.player.shop_title = comment;
    broadcast(w, EventType::PlayershopChange, None, k, true);
    let s = &w.session(sid)?.player;
    if s.shop_switch == 0 && s.shop_title.is_empty() {
        broadcast(w, EventType::PlayershopChangeClose, None, k, true);
    }
    Ok(())
}

fn setup(w: &mut World, sid: SessionId, k: ActorKey, title: &str, ids: &[u32], counts: &[u16], prices: &[u64]) -> HResult {
    w.session_mut(sid)?.player.shop_title = title.to_owned();
    let gm = gm_level(w, sid);
    w.pc_mut(k)?.player_shop_list.clear();
    for (i, &slot) in ids.iter().enumerate() {
        // a bad slot or a short counts/prices list ends the loop; the entries so far stay
        let (Some(&count), Some(&price)) = (counts.get(i), prices.get(i)) else { break };
        let pc = w.pc(k)?;
        if !pc.player_shop_list.contains_key(&slot) {
            let Some(item) = pc.inventory.get_item(slot) else { break };
            let d = lumeris_db::gd().items.items.base(item.id);
            let name = d.name.clone();
            let t = d.item_type;
            let pet = matches!(t, ItemType::PET | ItemType::PARTNER | ItemType::RIDE_PET | ItemType::RIDE_PARTNER);
            let furniture = matches!(
                t,
                ItemType::FURNITURE
                    | ItemType::FG_GARDEN_MODELHOUSE
                    | ItemType::FG_GARDEN_FLOOR
                    | ItemType::FG_ROOM_FLOOR
                    | ItemType::FG_FLYING_SAIL
                    | ItemType::FG_ROOM_WALL
            );
            let me = Some(pc.char_id);
            let msg = if t == ItemType::IRIS_CARD {
                Some(format!("Card item: [{name}] cannot be listed for trade."))
            } else if (d.equip_slots().is_empty() || pet) && !furniture && gm < 200 {
                Some(format!("Item cannot be listed: [{name}] cannot be listed for trade."))
            } else if !super::trade::transferable(item, gm, me) {
                // security: the trade rule (no-trade, DEMIC chip, foreign possession, transformed original)
                Some(format!("Item cannot be listed: [{name}] cannot be listed for trade."))
            } else if item.refine > 30 {
                Some(format!("Cannot list items with upgrade level 31 or above: [{name}]"))
            } else {
                None
            };
            if let Some(m) = msg {
                send_system_text(w, sid, &m);
                continue;
            }
            let item_id = item.id;
            let e = PlayerShopItem { inventory_id: slot, item_id, count: 0, price: 0 };
            w.pc_mut(k)?.player_shop_list.insert(slot, e);
        }
        let list = &mut w.pc_mut(k)?.player_shop_list;
        if count == 0 {
            list.remove(&slot);
        } else if let Some(e) = list.get_mut(&slot) {
            (e.count, e.price) = (count, price);
            w.send(sid, pk::shop_gold_update(slot, count, price));
        }
    }
    let open = !ids.is_empty() && !w.pc(k)?.player_shop_list.is_empty();
    w.session_mut(sid)?.player.shop_switch = u8::from(open);
    if !open {
        broadcast(w, EventType::PlayershopChangeClose, None, k, true);
    }
    let actor = w.pc(k)?.actor_id.0;
    w.send(sid, pk::shop_appear(actor, u8::from(open), title));
    Ok(())
}

/// Handles a purchase from a player shop (0x191A).
pub fn on_player_shop_sell_buy(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (seller_actor, list) = pk::parse_sell_buy(p)?;
    let bk = w.session_pc(sid)?;
    // security: buying from oneself is dropped
    let Some(sk) = super::pc_on_my_map(w, sid, seller_actor).filter(|&sk| sk != bk) else { return Ok(()) };
    // security: every entry is checked before anything moves, so a failure on a later entry (an unlisted slot, a
    // count above the listed one) never hands out earlier entries unpaid.
    let seen = w.session(sid)?.player.shop_seen.as_ref();
    let (buyer, seller) = (w.pc(bk)?, w.pc(sk)?);
    let mut gold: i64 = 0;
    let mut moves = Vec::with_capacity(list.len());
    let (sgm, sme) = (w.session_of(sk).map_or(0, |s| gm_level(w, s)), Some(seller.char_id));
    for &(slot, count) in &list {
        // security: the item must still pass the trade rule (it may have changed since listing)
        let item = super::trade::bag_item(w, sk, slot).filter(|it| super::trade::transferable(it, sgm, sme));
        // security: the slot must still hold the item that was listed
        let listed = seller.player_shop_list.get(&slot).filter(|l| item.is_some_and(|it| it.id == l.item_id));
        // security: the price and the item must be the ones the buyer was shown at 0x1900, so a price raised
        // meanwhile or cards taken out of the item are never charged; the stack may shrink.
        let same = |a: &Item, b: &Item| Item { stack: 0, ..a.clone() } == Item { stack: 0, ..b.clone() };
        let shown = |slot, price| {
            seen.is_some_and(|s| s.0 == sk && s.1.iter().any(|(sl, p, it)| *sl == slot && *p == price && item.is_some_and(|i| same(i, it))))
        };
        let listed = listed.filter(|l| shown(slot, l.price));
        let r = match (item, listed) {
            (None, _) | (_, None) => Some(-4),
            (Some(it), _) if it.id == 950000006 || it.id == 950000007 => Some(-1),
            _ if count == 0 => Some(-2),
            (Some(it), Some(l)) if it.stack < count || l.count < count => Some(-5),
            (Some(_), Some(l)) => {
                gold = gold.saturating_add(i64::try_from(l.price).unwrap_or(i64::MAX).saturating_mul(i64::from(count)));
                if buyer.gold() < gold {
                    Some(-7)
                } else if gold.saturating_add(seller.gold()) >= 999_999_999_999 {
                    Some(-9)
                } else {
                    None
                }
            }
        };
        if let Some(r) = r {
            w.send(sid, pk::shop_answer(r));
            return Ok(());
        }
        if let (Some(it), Some(l)) = (item, listed) {
            moves.push((slot, count, l.price, it.clone()));
        }
    }
    let (bname, sname) = (buyer.name.clone(), seller.name.clone());
    let ss = w.session_of(sk);
    let items = &lumeris_db::gd().items.items;
    let mut gold: i64 = 0;
    for (slot, count, price, mut item) in moves {
        let name = items.base(item.id).name.clone();
        let spc = w.pc_mut(sk)?;
        let before = spc.inventory.get_item(slot).map_or(0, |i| i.stack);
        let r = spc.inventory.delete_item(slot, i32::from(count), items);
        let left = spc.inventory.get_item(slot).map(|i| i.stack);
        // security: only what really left the seller is delivered and paid
        if before.saturating_sub(left.unwrap_or(0)) != count {
            continue;
        }
        gold = gold.saturating_add(i64::try_from(price).unwrap_or(i64::MAX).saturating_mul(i64::from(count)));
        let listed = spc.player_shop_list.get_mut(&slot).map(|e| {
            e.count -= count;
            e.count
        });
        if listed == Some(0) {
            spc.player_shop_list.remove(&slot);
        }
        let form = spc.form;
        spc.inventory.calc_payload_volume(form, items);
        if let Some(ss) = ss {
            match (r, left) {
                (InventoryDeleteResult::StackUpdated, Some(n)) => w.send(ss, item_count_update(slot, n)),
                _ => w.send(ss, item_delete(slot)),
            }
        }
        w.send(sid, pk::shop_gold_update(slot, listed.unwrap_or(0), price));
        let total = price.saturating_mul(u64::from(count));
        if let Some(ss) = ss {
            crate::pc::info::send_capacity(w, ss);
            send_system_text(w, ss, &format!("Player: {bname} purchased {count}x [{name}] from you for {total}G"));
            if let Some(t) = crate::l10n::strings().item_deleted.and_then(|t| crate::l10n::fmt_net(t, &[&name, &count]))
            {
                send_system_text(w, ss, &t);
            }
        }
        send_system_text(w, sid, &format!("Purchased {count}x [{name}] from player: {sname} for {total}G"));
        item.stack = count;
        if items.base(item.id).item_type == ItemType::PARTNER {
            item.actor_partner_id = 0;
        }
        crate::item::add_item(w, bk, item, true, false);
        crate::partner::possession::drop_stale(w, sk);
    }
    let b = w.pc_mut(bk)?;
    let g = b.gold() - gold;
    b.set_gold(g);
    let s = w.pc_mut(sk)?;
    let g = s.gold() + gold;
    s.set_gold(g);
    if s.player_shop_list.is_empty() {
        s.fictitious = false;
        if let Some(ss) = ss {
            w.session_mut(ss)?.player.shop_switch = 0;
        }
        broadcast(w, EventType::CharInfoUpdate, None, sk, true);
        // intentional: the close event is raised for the buyer, not the seller
        broadcast(w, EventType::PlayershopChangeClose, None, bk, true);
    }
    Ok(())
}

/// Handles closing the shop window (0x190C).
pub fn on_player_shop_buy_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.send(sid, pk::shop_close(0));
    Ok(())
}

/// Handles opening the shop setup (0x190A): the own shop closes and its list is cleared.
pub fn on_player_set_shop(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let k = w.session_pc(sid)?;
    let s = &mut w.session_mut(sid)?.player;
    s.shop_switch = 0;
    let title = s.shop_title.clone();
    let actor = w.pc(k)?.actor_id.0;
    w.send(sid, pk::setshop_open_setup(&title));
    w.send(sid, pk::shop_appear(actor, 0, &title));
    let pc = w.pc_mut(k)?;
    pc.player_shop_list.clear();
    pc.fictitious = false;
    broadcast(w, EventType::PlayershopChangeClose, None, k, true);
    Ok(())
}

/// A PC on self's map by char id.
fn pc_by_char_on_my_map(w: &World, sid: SessionId, c: u32) -> Option<(ActorKey, SessionId)> {
    let (s, k) = super::find_client(w, lumeris_db::ids::CharId(c))?;
    let map = w.pc(w.session_pc(sid).ok()?).ok()?.map_id;
    (w.pc(k).ok()?.map_id == map).then_some((k, s))
}

/// Handles viewing another player's equipment (0x0262).
pub fn on_player_equip_open(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let c = p.get_u32_at(2)?;
    let Some((tk, ts)) = pc_by_char_on_my_map(w, sid, c) else { return Ok(()) };
    let t = w.pc(tk)?;
    if t.fictitious {
        send_system_text(w, sid, "Cannot view equipment list of a fused character.");
        return Ok(());
    }
    if !t.show_equipment {
        send_system_text(w, sid, "The other player has disabled equipment list viewing.");
        return Ok(());
    }
    let mut out = vec![pk::equip_start(), pk::equip_name(&t.name)];
    for it in t.inventory.equipments().iter().flatten() {
        let c = t.inventory.get_container_type(it.slot) as u8;
        out.push(pk::equip_info(it.slot, c, it));
    }
    out.push(pk::equip_end());
    let me = w.pc(w.session_pc(sid)?)?.name.clone();
    // security: the notice goes out once per view, so a loop of requests cannot flood the target's chat
    let social = &mut w.session_mut(sid)?.social;
    if social.equip_view.replace(c) != Some(c) {
        send_system_text(w, ts, &format!("{me} is viewing your equipment list"));
    }
    for b in out {
        w.send(sid, b);
    }
    Ok(())
}

/// Handles closing an equipment view (0x0268).
pub fn on_player_equip_close(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let c = p.get_u32_at(2)?;
    let Some((_, ts)) = pc_by_char_on_my_map(w, sid, c) else { return Ok(()) };
    // security: only an open view closes, so the notice goes out once and only for the viewed char id
    let social = &mut w.session_mut(sid)?.social;
    if social.equip_view != Some(c) {
        return Ok(());
    }
    social.equip_view = None;
    let me = w.pc(w.session_pc(sid)?)?.name.clone();
    send_system_text(w, ts, &format!("{me} has closed the equipment viewing window."));
    Ok(())
}

/// Handles sitting on furniture (0x1C35 / 0x2064); -1 stands up (both ids 255).
pub fn on_player_furniture_sit(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (fid, unknown) = (p.get_u32_at(2)?, p.get_i32_at(6)?);
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    (pc.furniture_id, pc.furniture_id_old) = if unknown != -1 { (fid, unknown as u32) } else { (255, 255) };
    w.send(sid, pk::furniture_sit(fid, unknown));
    broadcast(w, EventType::FurnitureSit, None, k, true);
    Ok(())
}
