//! Recycle: the world recycle gauge, the delivery window and its submit.

use lumeris_db::data::gd;
use lumeris_lib::Packet;

use super::self_pc;
use crate::ids::SessionId;
use crate::packets::pc as pk;
use crate::world::World;
use crate::{HErr, HResult};

const GAUGE: &str = "Recycle_Percent";
const PC_POINTS: &str = "PC_Recycle_P";
const DELIVERY_CAP: u16 = 100;

fn gauge(w: &World) -> i32 {
    w.server_vars.ints.get(GAUGE).copied().unwrap_or(0)
}

/// Handles the recycle window request (0x226A).
pub fn on_activity_recycle_request(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let g = gauge(w);
    let (_, pc) = self_pc(w, sid).ok_or(HErr::NotInWorld)?;
    let b = pk::recycle_window(g as u16, pc.c_int[PC_POINTS] as u32);
    w.send(sid, b);
    Ok(())
}

/// Opens the recycle delivery window (called from scripts).
pub fn open_recycle_delivery(w: &mut World, sid: SessionId) {
    let g = gauge(w);
    let Some((_, pc)) = self_pc(w, sid) else {
        return;
    };
    let b = pk::recycle_delivery_window(g as u16, pc.c_int[PC_POINTS] as u32, 0, DELIVERY_CAP);
    // security: the submit (0x2276) is accepted only while this window is open; the script ends right after opening
    // it, so like master enhance it is not tied to the script run (cleared on map change/logout)
    if let Ok(s) = w.session_mut(sid) {
        s.item_window.recycle = Some(0);
    }
    w.send(sid, b);
}

/// Variable-length count of the delivery submit: `<= 0xFC` one byte, `0xFD` + u32, else fail.
fn var_count(p: &mut Packet, pos: &mut usize) -> Option<u32> {
    let b = p.get_u8_at(*pos).ok()?;
    *pos += 1;
    match b {
        0..=0xFC => Some(u32::from(b)),
        0xFD => {
            let v = p.get_u32_at(*pos).ok()?;
            *pos += 4;
            Some(v)
        }
        _ => None,
    }
}

/// Parses the recycle delivery submit: `None` = the handler is not called.
pub fn parse_recycle_submit(p: &mut Packet) -> Option<(Vec<u32>, Vec<u16>)> {
    let mut pos = 2;
    let n = var_count(p, &mut pos)?;
    if n > 100 {
        return None;
    }
    let slots = (0..n as usize).map(|i| p.get_u32_at(pos + 4 * i).ok()).collect::<Option<Vec<_>>>()?;
    pos += 4 * n as usize;
    let n2 = var_count(p, &mut pos)?;
    if n2 > 100 {
        return None;
    }
    let counts = (0..n2 as usize).map(|i| p.get_u16_at(pos + 2 * i).ok()).collect::<Option<Vec<_>>>()?;
    Some((slots, counts))
}

/// Handles the recycle delivery submit (0x2276).
pub fn on_activity_recycle_delivery_submit(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let Some((slots, counts)) = parse_recycle_submit(p) else {
        return Ok(());
    };
    let k = w.session_pc(sid)?;
    // security: only through an open delivery window, and no more than its cap of entries
    let Some(delivered) = w.session(sid)?.item_window.recycle else { return Ok(()) };
    if usize::from(delivered) + slots.len() > usize::from(DELIVERY_CAP) {
        return reject(w, sid, k);
    }
    let pc = w.pc(k)?;
    let items = &gd().items.items;
    // security: a repeated slot or a total past i32 rejects the whole submit before anything is removed, so one slot
    // cannot pass the stack check once per entry and be credited each time, and no sum can wrap.
    let mut seen = std::collections::HashSet::new();
    let mut total: i64 = 0;
    let mut points = Vec::with_capacity(slots.len());
    for (&slot, &count) in slots.iter().zip(&counts) {
        // security: bag items only; deleting a worn one here would skip the unequip cleanup and keep its skills
        let bag = pc.inventory.get_container_type(slot).is_bag();
        let valid =
            pc.inventory.get_item(slot).filter(|_| bag).and_then(|it| Some((it.stack, items.get(it.id)?))).filter(|(stack, d)| {
                !d.no_trade && d.world_recycle_point != 0 && count != 0 && u32::from(count) <= u32::from(*stack)
            });
        let Some((_, d)) = valid.filter(|_| seen.insert(slot)) else {
            return reject(w, sid, k);
        };
        total += i64::from(d.world_recycle_point) * i64::from(count);
        points.push(d.world_recycle_point);
    }
    let fits = |v: i64| i32::try_from(v).is_ok();
    if !fits(total) || !fits(i64::from(pc.c_int[PC_POINTS]) + total) || !fits(i64::from(gauge(w)) + total) {
        return reject(w, sid, k);
    }
    let stack = |w: &World, slot| w.pc(k).ok().and_then(|pc| pc.inventory.get_item(slot)).map_or(0, |it| it.stack);
    let mut credit: i64 = 0;
    for ((&slot, &count), pt) in slots.iter().zip(&counts).zip(points) {
        let before = stack(w, slot);
        crate::item::delete_item(w, k, slot, count, true);
        // Credit only what actually left the bag.
        let removed = before.saturating_sub(stack(w, slot)).min(count);
        credit += i64::from(pt) * i64::from(removed);
    }
    let contribution = credit as i32; // <= total, checked above
    if let Some(n) = w.session_mut(sid)?.item_window.recycle.as_mut() {
        *n += slots.len() as u16; // <= DELIVERY_CAP, checked above
    }
    let pc = w.pc_mut(k)?;
    pc.c_int[PC_POINTS] += contribution;
    let pcount = pc.c_int[PC_POINTS] as u32;
    let mut g = gauge(w) + contribution;
    if g >= 100 {
        g = 0;
        // the gauge reset is written first so the activation's save holds it
        w.server_vars.ints.insert(GAUGE.to_owned(), g);
        crate::timed::managers::recycle_world_buff_activate(w, chrono::Local::now().naive_local());
    }
    w.server_vars.ints.insert(GAUGE.to_owned(), g);
    w.send(sid, pk::recycle_delivery_result(0, g as u16, pcount));
    if contribution > 0 {
        w.send(sid, pk::recycle_worldlog(contribution as u64));
    }
    Ok(())
}

fn reject(w: &mut World, sid: SessionId, k: lumeris_db::ids::ActorKey) -> HResult {
    let b = pk::recycle_delivery_result(0xFE, gauge(w) as u16, w.pc(k)?.c_int[PC_POINTS] as u32);
    w.send(sid, b);
    Ok(())
}
