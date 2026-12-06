//! Player and NPC trade.

use std::collections::HashMap;

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::item::{ContainerType, Item, ItemType};
use lumeris_lib::Packet;

use super::{find_client, gm_level, in_script, me, social_mut};
use crate::HResult;
use crate::ids::SessionId;
use crate::packets::social::trade as pk;
use crate::script::pending::{Pending, resolve_pending};
use crate::world::World;

/// One side's trade state; `items` keeps the item id seen at trade-item so PERFORM can re-check it.
#[derive(Debug, Default, Clone)]
pub struct TradeState {
    pub target: Option<CharId>,
    pub trading: bool,
    pub confirmed: bool,
    pub performed: bool,
    /// this side received the request, so only it may answer (security: the requester cannot answer itself)
    pub invited: bool,
    /// (slot, item id, count); count 0 = an entry the server refused
    pub items: Vec<(u32, u32, u16)>,
    pub gold: i64,
}

fn state(w: &mut World, sid: SessionId) -> Option<&mut TradeState> {
    social_mut(w, sid).map(|s| &mut s.trade)
}

fn trade(w: &World, sid: SessionId) -> Option<&TradeState> {
    w.sessions.get(&sid).map(|s| &s.social.trade)
}

fn npc_trade(w: &World, sid: SessionId) -> bool {
    w.sessions.get(&sid).is_some_and(|s| matches!(s.script.pending, Some(Pending::Trade(_))))
}

/// A player trade window is open (other modules refuse item actions meanwhile).
pub fn is_trading(w: &World, sid: SessionId) -> bool {
    trade(w, sid).is_some_and(|t| t.trading)
}

/// A trade window is open or a partner is set (`trading || target.is_some()`); NPC clicks bounce while true.
pub fn in_trade(w: &World, sid: SessionId) -> bool {
    trade(w, sid).is_some_and(|t| t.trading || t.target.is_some())
}

/// The trade partner's session and PC.
fn partner(w: &World, sid: SessionId) -> Option<(SessionId, ActorKey)> {
    find_client(w, trade(w, sid)?.target?)
}

/// The partner only while both sides point at each other (security: a one-sided, possibly stale target is not
/// trusted, so a third party cannot cancel or answer into someone else's trade).
fn peer(w: &World, sid: SessionId) -> Option<(SessionId, ActorKey)> {
    let me = w.pc(w.session_pc(sid).ok()?).ok()?.char_id;
    partner(w, sid).filter(|&(ts, _)| trade(w, ts).is_some_and(|t| t.target == Some(me)))
}

/// [`peer`] with the trade window open on both sides.
fn trading_peer(w: &World, sid: SessionId) -> Option<(SessionId, ActorKey)> {
    peer(w, sid).filter(|&(ts, _)| [sid, ts].iter().all(|&s| trade(w, s).is_some_and(|t| t.trading)))
}

/// An item in a bag (security: equipped items and other containers are not tradeable).
pub(super) fn bag_item(w: &World, k: ActorKey, slot: u32) -> Option<&Item> {
    let inv = &w.pc(k).ok()?.inventory;
    let c = inv.get_container_type(slot);
    matches!(c, ContainerType::Body | ContainerType::RightBag | ContainerType::LeftBag | ContainerType::BackBag)
        .then(|| inv.get_item(slot))
        .flatten()
}

/// Ends the trade for one side: clears the state; any `kind` other than 1 (2 or 3) also sends END.
fn send_trade_end(w: &mut World, sid: SessionId, kind: u8) {
    if let Some(t) = state(w, sid) {
        *t = TradeState::default();
    }
    if kind != 1 {
        w.send(sid, pk::end());
    }
}

/// Trade request (0x0A0A): checks both sides, sends the invite to the target and the result code to the sender.
pub fn on_trade_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let actor = p.get_u32_at(2)?;
    let (k, c) = me(w, sid)?;
    let Some(tk) = super::pc_on_my_map(w, sid, actor) else { return Ok(()) };
    let Some(ts) = w.session_of(tk) else { return Ok(()) };
    let (me_pc, t) = (w.pc(k)?, w.pc(tk)?);
    // security: a crafted request naming oneself is ignored
    if t.char_id == c {
        return Ok(());
    }
    let busy = |s| trade(w, s).is_some_and(|t| t.trading);
    let blocked = |pc: &lumeris_db::actor::ActorPc, fishing: bool| {
        (fishing && pc.buff.test(BuffFlag::FishingState))
            || [BuffFlag::Dead, BuffFlag::Confused, BuffFlag::Frozen, BuffFlag::Paralysis]
                .into_iter()
                .chain([BuffFlag::Sleep, BuffFlag::Stone, BuffFlag::Stun])
                .any(|f| pc.buff.test(f))
    };
    let result: i32 = if busy(sid) {
        -1
    } else if in_script(w, sid) {
        -2
    } else if busy(ts) {
        -3
    } else if in_script(w, ts) {
        -4
    } else if me_pc.golem_id.is_some() {
        -7
    } else if t.golem_id.is_some() {
        -8
    } else if me_pc.possession_target != 0 {
        -9
    } else if t.possession_target != 0 {
        -10
    } else if !t.can_trade {
        -11
    } else if blocked(me_pc, true) || blocked(t, false) {
        -12
    } else if (i32::from(me_pc.x) - i32::from(t.x)).abs() > 300 || (i32::from(me_pc.y) - i32::from(t.y)).abs() > 300 {
        -13
    } else {
        0
    };
    if result == 0 {
        let (tc, name) = (t.char_id, me_pc.name.clone());
        if let Some(s) = state(w, sid) {
            // security: the requester's stale invite flag is cleared, so it cannot answer its own request
            (s.target, s.invited) = (Some(tc), false);
        }
        w.send(ts, pk::request(&name));
        if let Some(s) = state(w, ts) {
            (s.target, s.invited) = (Some(c), true);
        }
    }
    w.send(sid, pk::request_result(result));
    Ok(())
}

/// Answer to a trade request (0x0A0D): 1 opens the window on both sides, anything else sends -6 to the requester.
pub fn on_trade_request_answer(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let answer = p.get_u8_at(2)?;
    let k = w.session_pc(sid)?;
    if !trade(w, sid).is_some_and(|t| t.invited && !t.trading) {
        return Ok(());
    }
    let Some((ts, tk)) = peer(w, sid) else { return Ok(()) };
    if w.pc(tk)?.map_id != w.pc(k)?.map_id {
        return Ok(());
    }
    if let Some(t) = state(w, sid) {
        t.invited = false;
    }
    if answer == 1 {
        for s in [sid, ts] {
            if let Some(t) = state(w, s) {
                (t.trading, t.confirmed, t.performed) = (true, false, false);
            }
        }
        let (mine, theirs) = (w.pc(k)?.name.clone(), w.pc(tk)?.name.clone());
        w.send(sid, pk::start(&theirs, 0));
        w.send(sid, pk::status(true, false));
        w.send(ts, pk::start(&mine, 0));
        w.send(ts, pk::status(true, false));
    } else {
        for s in [sid, ts] {
            if let Some(t) = state(w, s) {
                t.target = None;
            }
        }
        w.send(ts, pk::request_result(-6));
    }
    Ok(())
}

/// The trade transfer rule, shared by golem and player shop (security: they apply the same checks).
pub(crate) fn transferable(it: &Item, gm: u8, me: Option<CharId>) -> bool {
    let data = lumeris_db::gd().items.items.base(it.id);
    let foreign = it.possession_owner.is_some_and(|o| Some(o) != me);
    // security: a transformed source item (change_mode) is not tradeable, else both it and its product could be
    // kept; a product (change_mode2) stays with its maker, else another character's product could cancel (free) a
    // pricier source item
    let transform = it.change_mode || it.change_mode2;
    !((gm < 100 && (data.no_trade || data.item_type == ItemType::DEMIC_CHIP)) || foreign || transform)
}

/// Validates a trade-item list against the owner's bags: refused entries keep count 0, counts are clamped to the
/// stack, and a slot named twice cannot offer more than its stack in total (security).
fn checked_list(w: &World, sid: SessionId, list: &[(u32, u16)]) -> Vec<(u32, u32, u16, Option<Item>)> {
    let Ok(k) = w.session_pc(sid) else { return Vec::new() };
    let gm = gm_level(w, sid);
    let me = w.pc(k).map(|p| p.char_id).ok();
    let mut left: HashMap<u32, u16> = HashMap::new();
    list.iter()
        .map(|&(slot, count)| {
            let Some(it) = bag_item(w, k, slot) else { return (slot, 0, 0, None) };
            if !transferable(it, gm, me) {
                return (slot, 0, 0, None);
            }
            let rest = left.entry(slot).or_insert(it.stack);
            let n = count.min(*rest);
            *rest -= n;
            let mut shown = it.clone();
            shown.stack = n;
            (slot, it.id, n, (n > 0).then_some(shown))
        })
        .collect()
}

/// Trade item list (0x0A1B): stores the checked offer and shows it to the partner (NPC trades go to
/// [`trade_item_npc`]).
pub fn on_trade_item(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (list, gold) = pk::parse_item(p)?;
    if npc_trade(w, sid) {
        return trade_item_npc(w, sid, &list);
    }
    let Some((ts, _)) = trading_peer(w, sid) else { return Ok(()) };
    reset_flags(w, sid, Some(ts));
    let checked = checked_list(w, sid, &list);
    if let Some(t) = state(w, sid) {
        t.items = checked.iter().map(|&(s, id, n, _)| (s, id, n)).collect();
        t.gold = gold;
    }
    w.send(ts, pk::item_head());
    for (slot, _, _, item) in checked {
        if let Some(item) = item {
            w.send(ts, pk::item_info(slot, &item));
        }
    }
    w.send(ts, pk::gold(gold));
    w.send(ts, pk::item_foot());
    Ok(())
}

/// A new list after a non-empty one clears all four flags and re-sends STATUS(true, false) to both.
/// security: a previous gold amount or any set flag also resets, so a gold-only offer cannot be swapped for nothing
/// after the other side has confirmed or performed.
fn reset_flags(w: &mut World, sid: SessionId, ts: Option<SessionId>) {
    let flagged = |w: &World, s| trade(w, s).is_some_and(|t| t.confirmed || t.performed);
    if trade(w, sid).is_some_and(|t| !t.items.is_empty() || t.gold != 0)
        || flagged(w, sid)
        || ts.is_some_and(|ts| flagged(w, ts))
    {
        for s in std::iter::once(sid).chain(ts) {
            if let Some(t) = state(w, s) {
                (t.confirmed, t.performed) = (false, false);
            }
            w.send(s, pk::status(true, false));
        }
    }
}

/// NPC trade item list: stores the checked list and its recycle value. Per item the unit price is `price`, raised
/// to 10 below 5, 0 for price 0, capped at 500; furniture 2000; equipment `1000 + 1000 * slots` capped at 5000. The
/// total is `price * count / 100`. The client is sent gold 0.
fn trade_item_npc(w: &mut World, sid: SessionId, list: &[(u32, u16)]) -> HResult {
    let k = w.session_pc(sid)?;
    reset_flags(w, sid, None);
    let checked = checked_list(w, sid, list);
    let mut gold: i64 = 0;
    for (_, id, n, _) in &checked {
        if *n == 0 {
            continue;
        }
        let d = lumeris_db::gd().items.items.base(*id);
        let mut g = i64::from(d.price);
        if g < 5 {
            g = 10;
        }
        if d.price == 0 {
            g = 0;
        }
        if g > 500 {
            g = 500;
        }
        if d.item_type == ItemType::FURNITURE {
            g = 2000;
        }
        let slots = d.equip_slots().len() as i64;
        if slots > 0 {
            g = (1000 + 1000 * slots).min(5000);
        }
        gold += g * i64::from(*n) / 100;
    }
    if let Some(t) = state(w, sid) {
        t.items = checked.iter().map(|&(s, id, n, _)| (s, id, n)).collect();
        t.gold = gold;
    }
    let _ = k;
    w.send(sid, pk::gold(0));
    Ok(())
}

/// Trade confirm (0x0A14): 0 clears, 1 sets the flag; once both sides confirmed, both may perform.
pub fn on_trade_confirm(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let st = p.get_u8_at(2)?;
    let set = |w: &mut World, s| {
        if let Some(t) = state(w, s) {
            match st {
                0 => t.confirmed = false,
                1 => t.confirmed = true,
                _ => {}
            }
        }
    };
    if npc_trade(w, sid) {
        set(w, sid);
        if trade(w, sid).is_some_and(|t| t.confirmed) {
            w.send(sid, pk::status(false, true));
        }
        return Ok(());
    }
    let Some((ts, _)) = trading_peer(w, sid) else { return Ok(()) };
    set(w, sid);
    if trade(w, sid).is_some_and(|t| t.confirmed) && trade(w, ts).is_some_and(|t| t.confirmed) {
        w.send(sid, pk::status(false, true));
        w.send(ts, pk::status(false, true));
    }
    Ok(())
}

/// Re-checks a stored list right before the transfer (security): same item id, enough stack in total.
fn still_valid(w: &World, sid: SessionId, items: &[(u32, u32, u16)]) -> bool {
    let Ok(k) = w.session_pc(sid) else { return false };
    let (gm, me) = (gm_level(w, sid), w.pc(k).map(|p| p.char_id).ok());
    let mut need: HashMap<u32, (u32, u32)> = HashMap::new();
    for &(slot, id, n) in items.iter().filter(|e| e.2 > 0) {
        let e = need.entry(slot).or_insert((id, 0));
        if e.0 != id {
            return false;
        }
        e.1 += u32::from(n);
    }
    // security: the transfer rule is re-checked at commit, so a possession or transform after trade-item refuses
    need.iter().all(|(&slot, &(id, n))| {
        bag_item(w, k, slot).is_some_and(|it| it.id == id && u32::from(it.stack) >= n && transferable(it, gm, me))
    })
}

/// Trade perform (0x0A15): once both sides performed and confirmed, swaps items and gold and ends the trade.
pub fn on_trade_perform(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let st = p.get_u8_at(2)?;
    if npc_trade(w, sid) {
        return perform_npc(w, sid);
    }
    let k = w.session_pc(sid)?;
    let Some((ts, tk)) = trading_peer(w, sid) else { return Ok(()) };
    if let Some(t) = state(w, sid) {
        match st {
            0 => t.performed = false,
            1 => t.performed = true,
            _ => {}
        }
    }
    let (Some(mine), Some(theirs)) = (trade(w, sid).cloned(), trade(w, ts).cloned()) else { return Ok(()) };
    if !(mine.performed && theirs.performed) {
        return Ok(());
    }
    // security: PERFORM alone never swaps; both sides must have confirmed the current offer
    if !(mine.confirmed && theirs.confirmed) {
        return Ok(());
    }
    // security: gold stays i64 with checked sums, so no amount can overflow or truncate.
    const CAP: i64 = 10_000_000_000;
    let (g1, g2) = (w.pc(k)?.gold(), w.pc(tk)?.gold());
    let gold_ok = g1 >= mine.gold
        && g2 >= theirs.gold
        && g1.checked_add(theirs.gold).is_some_and(|v| v < CAP)
        && g2.checked_add(mine.gold).is_some_and(|v| v < CAP);
    if gold_ok && still_valid(w, sid, &mine.items) && still_valid(w, ts, &theirs.items) {
        // security: both sides move within this one step
        w.send(sid, pk::end());
        perform_trade(w, sid, k, tk, &mine);
        w.send(ts, pk::end());
        perform_trade(w, ts, tk, k, &theirs);
    }
    send_trade_end(w, sid, 1);
    send_trade_end(w, ts, 1);
    Ok(())
}

/// Moves one side's offer (items and gold) from `from` to `to` and sends both gold updates.
fn perform_trade(w: &mut World, sid: SessionId, from: ActorKey, to: ActorKey, t: &TradeState) {
    for &(slot, _, n) in t.items.iter().filter(|e| e.2 > 0) {
        let Some(mut item) = bag_item(w, from, slot).cloned() else { continue };
        // security: only what really left the giver arrives
        item.stack = crate::item::delete_item(w, from, slot, n, true);
        if item.stack == 0 {
            continue;
        }
        if item.actor_partner_id != 0 {
            crate::partner::partner::reset_for_transfer(w, item.actor_partner_id);
        }
        crate::item::add_item(w, to, item, true, false);
    }
    if let Ok(pc) = w.pc_mut(from) {
        let g = pc.gold() - t.gold;
        pc.set_gold(g);
    }
    crate::pc::info::send_gold_update(w, sid);
    if let Some(ts) = w.session_of(to) {
        if let Ok(pc) = w.pc_mut(to) {
            let g = pc.gold() + t.gold;
            pc.set_gold(g);
        }
        crate::pc::info::send_gold_update(w, ts);
    }
}

/// Completes an NPC trade: takes the items, credits the value as CP when `TrashBinRecord` is set, and hands the
/// taken items to the waiting script.
fn perform_npc(w: &mut World, sid: SessionId) -> HResult {
    let k = w.session_pc(sid)?;
    let t = trade(w, sid).cloned().unwrap_or_default();
    w.send(sid, pk::end());
    let mut out = Vec::new();
    if still_valid(w, sid, &t.items) {
        for &(slot, _, n) in t.items.iter().filter(|e| e.2 > 0) {
            let Some(mut item) = bag_item(w, k, slot).cloned() else { continue };
            item.stack = crate::item::delete_item(w, k, slot, n, true);
            if item.stack > 0 {
                out.push(item);
            }
        }
        let pc = w.pc_mut(k)?;
        if pc.t_int["TrashBinRecord"] == 1 {
            let cp = pc.cp().saturating_add(u32::try_from(t.gold).unwrap_or(0));
            pc.set_cp(cp);
            pc.t_int["TrashBinRecord"] = 0;
        }
    }
    crate::pc::info::send_gold_update(w, sid);
    resolve_pending(w, sid, |p| match p {
        Pending::Trade(tx) => {
            let _ = tx.send(out);
            Ok(())
        }
        other => Err(other),
    });
    send_trade_end(w, sid, 1);
    Ok(())
}

/// Trade cancel (0x0A16): ends the trade on both sides with END(3); an NPC trade hands the script an empty list.
pub fn on_trade_cancel(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if npc_trade(w, sid) {
        resolve_pending(w, sid, |p| match p {
            Pending::Trade(tx) => {
                let _ = tx.send(Vec::new());
                Ok(())
            }
            other => Err(other),
        });
        send_trade_end(w, sid, 3);
        return Ok(());
    }
    if let Some((ts, _)) = peer(w, sid) {
        send_trade_end(w, ts, 3);
    } else if trade(w, sid).is_none_or(|t| t.target.is_none()) {
        return Ok(());
    }
    send_trade_end(w, sid, 3);
    Ok(())
}

/// Logout ends the trade: the partner gets END(3) so it keeps no dangling target.
pub fn on_logout(w: &mut World, sid: SessionId) {
    if let Some((ts, _)) = peer(w, sid) {
        send_trade_end(w, ts, 3);
    }
    if let Some(t) = state(w, sid) {
        *t = TradeState::default();
    }
}

/// Opens an NPC trade window for a script: START{name, 1} + STATUS.
pub fn start_npc(w: &mut World, sid: SessionId, name: &str) {
    if let Some(t) = state(w, sid) {
        *t = TradeState::default();
    }
    w.send(sid, pk::start(name, 1));
    w.send(sid, pk::status(true, false));
}
