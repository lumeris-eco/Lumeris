//! NPC click and the virtual-point shops.

use std::sync::Arc;

use futures::future::BoxFuture;
use lumeris_db::actor::PlayerUsingShopType;
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::econ::shop::VShopDb;
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::Item;
use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::quest as P;
use crate::packets::script as S;
use crate::script::{event_activate, script_busy, send_event_end, send_event_start};
use crate::server::{Server, StepKind};
use crate::world::World;

/// The "bounce" of a refused click: START, start-result, current-event, END.
pub fn bounce(w: &mut World, sid: SessionId, id: u32) {
    send_event_start(w, sid, id);
    w.send(sid, S::current_event(id));
    send_event_end(w, sid);
}

/// A dynamic event actor (tent, script-spawned event) with this event id stands on the map.
fn event_actor_near(w: &World, map: &crate::world::map::Map, id: u32, near: impl Fn(i16, i16) -> bool) -> bool {
    map.actors_by_id.values().any(|&a| {
        matches!(w.resolve(a).map(|m| &m.actor), Some(lumeris_db::actor::Actor::Event(e)) if e.event_id == id && near(e.base.x, e.base.y))
    })
}

/// A map event of `id` within 3 tiles of the tile `(x, y)` (the event-start range check).
fn map_event_near(map: &crate::world::map::Map, id: u32, x: i32, y: i32) -> bool {
    map.info.events.get(&id).is_some_and(|pos| {
        pos.iter().any(|&(ex, ey)| (i32::from(ex) - x).abs() <= 3 && (i32::from(ey) - y).abs() <= 3)
    })
}

/// Handles c-npc-event-start (0x05E6).
pub fn on_npc_event_start(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = P::parse_event_start(&p.data)?;
    let k = w.session_pc(sid)?;
    if script_busy(w, sid) || crate::social::trade::in_trade(w, sid) || w.pc(k)?.buff.test(BuffFlag::GetReadyPossession) {
        tracing::debug!("event {id} refused: busy (event {:?}, pending {})", w.sessions.get(&sid).and_then(|s| s.script.current_event), w.sessions.get(&sid).is_some_and(|s| s.script.pending.is_some()));
        bounce(w, sid, id);
        return Ok(());
    }
    // security: item scripts run only from a real item use; a client cannot start one by id.
    if w.script.registry.get(id).is_some_and(|d| matches!(d.kind, crate::script::EventKind::Item)) {
        bounce(w, sid, id);
        return Ok(());
    }
    let pc = w.pc(k)?;
    let (px, py, map_id) = (pc.x, pc.y, pc.map_id);
    let map = w.maps.get(&map_id).ok_or(crate::HErr::Gone("map"))?;
    let (width, height) = (map.info.width, map.info.height);
    let far = |a: i16, b: i16| (i32::from(a) - i32::from(b)).abs() > 700;
    let (tx, ty) = (i32::from(pos_x16to8(px, width)), i32::from(pos_y16to8(py, height)));
    if id >= 11_000_000 {
        if let Some(npc) = gd().npcs.get(id) {
            let expect = match &map.inst {
                Some(_) if map.ori_id != 0 => map.ori_id,
                // intentional (client-visible): the u32 multiply wraps.
                Some(_) => map.id.wrapping_mul(100) / 1000,
                None => map.id,
            };
            if npc.map_id != expect
                || far(px, pos_x8to16(npc.x, width))
                || far(py, pos_y8to16(npc.y, height))
            {
                tracing::debug!("event {id} refused: out of reach");
                bounce(w, sid, id);
                return Ok(());
            }
        } else if !event_actor_near(w, map, id, |x, y| !far(px, x) && !far(py, y)) && !map_event_near(map, id, tx, ty) {
            // security: a non-NPC event >= 11M (built-in portals, internal events) runs only when it is in reach, like
            // an NPC or an area event.
            bounce(w, sid, id);
            return Ok(());
        }
    } else if id != 10000315 && id != 10000316 && !map_event_near(map, id, tx, ty) {
        crate::pc::info::send_hack(w, sid);
        bounce(w, sid, id);
        return Ok(());
    }
    tracing::debug!("event {id} start");
    super::mission::on_talk_npc(w, sid, id);
    event_activate(w, sid, id);
    Ok(())
}

/// Opens the VShop category list (no shop-in-use check).
pub fn v_shop_open(w: &mut World, sid: SessionId, k: ActorKey) {
    // the balance shown is the copy loaded at login; the buy itself charges the stored total
    let Ok(points) = w.pc(k).map(|p| p.vshop_points) else { return };
    let names: Vec<&str> = gd().econ.eco_shop.categories.iter().map(|c| c.name.as_str()).collect();
    w.send(sid, P::vshop_category(points, &names));
    if let Ok(s) = w.session_mut(sid) {
        s.quest.vshop_closed = Some(false);
    }
}

/// Opens the NC, G or G-action shop; returns when a shop is already in use. intentional: when the category names
/// give fewer than 2 bytes the packet fails with an error; the NC shop then sets no state, the G and G-action shops
/// set theirs before the error. security: the mall gate (`vshop_closed`) is left alone, these shops go by
/// `using_shop_type`, so opening one never opens mall buys.
pub fn nc_shop_open(w: &mut World, sid: SessionId, k: ActorKey, kind: PlayerUsingShopType) -> Result<(), String> {
    let e = &gd().econ;
    let (shop, wire_type) = match kind {
        PlayerUsingShopType::NcShop => (&e.nc_shop, 1),
        PlayerUsingShopType::GShop => (&e.g_shop, 0),
        PlayerUsingShopType::GShopAction => (&e.g_shop_action, 0),
        PlayerUsingShopType::None => return Ok(()),
    };
    let Ok(pc) = w.pc(k) else { return Ok(()) };
    if pc.using_shop_type != PlayerUsingShopType::None {
        return Ok(());
    }
    let point = if kind == PlayerUsingShopType::NcShop { pc.ncpoint() } else { pc.gold() as u32 };
    let names: Vec<&str> = shop.categories.iter().map(|c| c.name.as_str()).collect();
    let p = P::ncshop_category(point, wire_type, &names);
    if (p.is_ok() || kind != PlayerUsingShopType::NcShop)
        && let Ok(pc) = w.pc_mut(k)
    {
        pc.using_shop_type = kind;
    }
    w.send(sid, p?);
    Ok(())
}

/// Handles c-ncshop-close (0x062D).
pub fn on_nc_shop_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let k = w.session_pc(sid)?;
    w.pc_mut(k)?.using_shop_type = PlayerUsingShopType::None;
    w.session_mut(sid)?.quest.vshop_closed = Some(true);
    Ok(())
}

/// Sends one category page: header, one info per item in table order, footer.
fn send_category_page(
    w: &mut World,
    sid: SessionId,
    nc: bool,
    page: u32,
    cat: &lumeris_db::econ::shop::VShopCategory,
) {
    w.send(sid, P::shop_info_header(nc, page));
    for i in cat.items.iter() {
        w.send(
            sid,
            P::shop_info(nc, i.points, i.item_id, i.comment.as_deref()),
        );
    }
    w.send(sid, P::shop_info_footer(nc));
}

/// Handles c-ncshop-category-request (0x062E): GShop and GShopAction by list position, every other shop type (None
/// included) by NC key `page + 1`.
pub fn on_nc_shop_category_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let page = P::parse_u32(&p.data)?;
    let k = w.session_pc(sid)?;
    let e = &gd().econ;
    let cat = match w.pc(k)?.using_shop_type {
        PlayerUsingShopType::GShop => e.g_shop.by_position(page as usize),
        PlayerUsingShopType::GShopAction => e.g_shop_action.by_position(page as usize),
        _ => page.checked_add(1).and_then(|key| e.nc_shop.get(key)),
    };
    if let Some(cat) = cat {
        send_category_page(w, sid, true, page, cat);
    }
    Ok(())
}

/// The wallet a virtual-point shop buy spends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wallet {
    VShop,
    Nc,
    Gold,
}

/// What a buy grants once paid: the items and the total price.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuyPlan {
    pub items: Vec<Item>,
    pub total: u64,
}

/// The common part of every virtual-point shop buy. security: an id in no category of `shop` is neither charged nor
/// given, and a count above `u16::MAX` is skipped, so the stack is never truncated while the full count is charged.
/// The sum is checked: `None` on overflow.
pub fn buy_plan(shop: &VShopDb, req: &[(u32, u32)]) -> Option<BuyPlan> {
    let mut plan = BuyPlan {
        items: Vec::new(),
        total: 0,
    };
    for &(id, count) in req {
        // an id unknown to the item table is skipped before anything is charged
        let Some((_, si)) = shop
            .find_item(id)
            .filter(|_| gd().items.items.get(id).is_some())
        else {
            continue;
        };
        let Ok(stack) = u16::try_from(count) else {
            continue;
        };
        if stack == 0 {
            continue;
        }
        plan.total = plan
            .total
            .checked_add(u64::from(si.points) * u64::from(count))?;
        let mut item = gd().items.items.new_item(id, true);
        item.stack = stack;
        if si.rental_minutes > 0 {
            item.rental = true;
            item.rental_time = rental_until(si.rental_minutes);
        }
        plan.items.push(item);
    }
    (plan.total <= u64::from(u32::MAX)).then_some(plan)
}

/// The rental expiry `minutes` from now as a binary date: the local-kind flag (top bit) | UTC ticks (100 ns since
/// 0001-01-01).
fn rental_until(minutes: i32) -> i64 {
    let t =
        chrono::Utc::now() + chrono::TimeDelta::try_minutes(i64::from(minutes)).unwrap_or_default();
    let ticks = t
        .timestamp_micros()
        .saturating_mul(10)
        .saturating_add(621_355_968_000_000_000);
    i64::MIN | ticks
}

/// Spends `total` from the PC's in-memory wallet and adds the items, in one step; false (nothing changed) when the
/// wallet is short.
pub fn pay_and_give(w: &mut World, k: ActorKey, wallet: Wallet, plan: BuyPlan) -> bool {
    let Ok(pc) = w.pc_mut(k) else { return false };
    let total = plan.total;
    match wallet {
        Wallet::Gold => {
            if pc.gold() < total as i64 {
                return false;
            }
            pc.set_gold(pc.gold() - total as i64);
        }
        Wallet::Nc => {
            if u64::from(pc.ncpoint()) < total {
                return false;
            }
            pc.set_ncpoint(pc.ncpoint() - total as u32);
        }
        Wallet::VShop => {
            if u64::from(pc.vshop_points) < total {
                return false;
            }
            pc.used_vshop_points = pc.used_vshop_points.saturating_add(total as u32);
            pc.vshop_points -= total as u32;
        }
    }
    for item in plan.items {
        crate::item::add_item(w, k, item, true, false);
    }
    true
}

/// Handles c-ncshop-buy (0x0632): the shop and wallet follow `using_shop_type`.
pub fn on_nc_shop_buy(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let req = P::parse_shop_buy(&p.data)?;
    let k = w.session_pc(sid)?;
    let e = &gd().econ;
    let (shop, wallet) = match w.pc(k)?.using_shop_type {
        PlayerUsingShopType::GShop => (&e.g_shop, Wallet::Gold),
        PlayerUsingShopType::GShopAction => (&e.g_shop_action, Wallet::Gold),
        PlayerUsingShopType::NcShop => (&e.nc_shop, Wallet::Nc),
        PlayerUsingShopType::None => return Ok(()),
    };
    if let Some(plan) = buy_plan(shop, &req) {
        pay_and_give(w, k, wallet, plan);
    }
    Ok(())
}

/// Handles c-vshop-close (0x0641).
pub fn on_v_shop_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.session_mut(sid)?.quest.vshop_closed = Some(true);
    Ok(())
}

/// The synchronous part of c-vshop-category-request (0x064A): the ECO shop key is `page`.
pub fn v_shop_category_request(w: &mut World, sid: SessionId, data: &[u8]) -> HResult {
    let page = P::parse_u32(data)?;
    if w.session(sid)?.quest.vshop_closed() {
        return Ok(());
    }
    if let Some(cat) = gd().econ.eco_shop.get(page) {
        send_category_page(w, sid, false, page, cat);
    }
    Ok(())
}

/// Handles c-vshop-category-request (0x064A).
pub fn on_v_shop_category_request(
    srv: &Arc<Server>,
    sid: SessionId,
    data: Vec<u8>,
) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        let _ = srv.step(StepKind::Packet(0x064A), |w| {
            v_shop_category_request(w, sid, &data)
        });
    })
}

/// The first step of a VShop buy: the plan and the account, if the shop is open.
pub fn v_shop_buy_plan(
    w: &World,
    sid: SessionId,
    data: &[u8],
) -> Result<Option<(ActorKey, u32, BuyPlan)>, crate::HErr> {
    let req = P::parse_shop_buy(data)?;
    let s = w.session(sid)?;
    if s.quest.vshop_closed() {
        return Ok(None);
    }
    let k = w.session_pc(sid)?;
    let account = w.pc(k)?.account_id.0;
    Ok(buy_plan(&gd().econ.eco_shop, &req).map(|p| (k, account, p)))
}

/// Handles c-vshop-buy (0x0654). The points live in the login table (reloaded on each property read): the charge is
/// one atomic `add_vshop` delta that fails below 0, and the items are added only after it succeeds, so a refused or
/// failed charge gives nothing.
pub fn on_v_shop_buy(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        let Ok(Some((k, account, plan))) =
            srv.step(StepKind::Packet(0x0654), |w| v_shop_buy_plan(w, sid, &data))
        else {
            return;
        };
        let Some(db) = srv.db.as_ref() else {
            // no database (tests): the in-memory points are the only copy
            srv.step(StepKind::Packet(0x0654), |w| {
                pay_and_give(w, k, Wallet::VShop, plan)
            });
            return;
        };
        let total = plan.total as i64;
        let charged = if total == 0 {
            db.get_vshop(account).await
        } else {
            db.add_vshop(account, -total, total).await
        };
        let Ok((points, used)) = charged else {
            tracing::debug!(
                "VShop buy of account {account} refused: not enough points or DB error"
            );
            return;
        };
        let given = srv.step(StepKind::Packet(0x0654), |w| {
            // a golem or possession host can outlive its session; its logout save is already queued
            let live = w.session(sid).is_ok_and(|s| s.state != crate::session::SessionState::Disconnected)
                && w.session_pc(sid).ok() == Some(k);
            let Some(pc) = w.pc_mut(k).ok().filter(|_| live) else { return false };
            pc.vshop_points = points;
            pc.used_vshop_points = used;
            for item in plan.items {
                crate::item::add_item(w, k, item, true, false);
            }
            true
        });
        // security: if the session ended (duplicate login, kick, shutdown) during the charge, the points go back.
        if !given && total != 0 && db.add_vshop(account, total, -total).await.is_err() {
            tracing::error!("VShop refund of {total} points to account {account} failed");
        }
    })
}
