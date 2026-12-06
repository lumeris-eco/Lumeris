//! Fishing bait and fish book handlers.

use lumeris_db::data::gd;
use lumeris_db::econ::fish::{FishBookPage, is_bait};
use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::combat as pk;
use crate::world::World;

/// Handles c-ff-fishbait-equip (0x216C): equips the bait in `slot`, or unequips with slot 0.
pub fn on_fish_baits_equip(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = pk::parse_u32_at2(&p.data)?;
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    let reply = if slot == 0 {
        pc.equiped_bait_id = 0;
        (0, 1)
    } else {
        // the slot must hold a bait the PC owns (server-side lookup in its own inventory)
        let Some(id) = pc.inventory.get_item(slot).map(|i| i.id).filter(|&id| is_bait(id)) else { return Ok(()) };
        pc.equiped_bait_id = id;
        (slot, 0)
    };
    w.send(sid, pk::fishbait_equip_result(reply.0, reply.1));
    Ok(())
}

/// Handles c-ff-fishbait-window-close (0x216E): nothing to do.
pub fn on_fish_bait_window_close(_w: &mut World, _sid: SessionId, _p: &mut Packet) -> HResult {
    Ok(())
}

/// Handles c-ff-fishbook-open (0x2170).
pub fn on_fish_book_open(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.session_mut(sid)?.combat.fish_book_page = -1;
    w.send(sid, pk::fishbook_open());
    Ok(())
}

/// The book page for an i32 page index; outside the u8 range is "no page", never truncated.
fn book_page(page: i32) -> Option<&'static FishBookPage> {
    gd().econ.fish_book.page(u8::try_from(page).ok()?)
}

fn page_mask(w: &World, sid: SessionId, page: i32) -> Result<i32, crate::HErr> {
    let pc = w.pc(w.session_pc(sid)?)?;
    Ok(if page >= 0 { pc.c_int[format!("FishBook_{page}").as_str()] } else { 0 })
}

fn complete(page: Option<&FishBookPage>, mask: i32) -> bool {
    page.is_some_and(|b| (mask & i32::from(b.full_mask)) == i32::from(b.full_mask))
}

/// Handles c-ff-fishbook-page-request (0x2172).
pub fn on_fish_book_page_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let indices = pk::parse_fishbook_page_request(&p.data)?;
    let page = indices.first().map_or(-1, |&i| i32::from(i / 16));
    let mask = page_mask(w, sid, page)?;
    w.session_mut(sid)?.combat.fish_book_page = page;
    let caught = indices
        .iter()
        .take(16)
        .enumerate()
        .filter(|&(_, &idx)| mask & (1 << (idx % 16)) != 0)
        .fold(0u16, |c, (i, _)| c | (1 << i));
    let flag = if complete(book_page(page), mask) { 0 } else { 1 };
    w.send(sid, pk::fishbook_page(caught, flag));
    Ok(())
}

/// Handles c-ff-fishbook-reward (0x2171). The claim flag is set before the reward in the same step, so a
/// repeated packet gets 0xFE and cannot claim twice.
pub fn on_fish_book_reward(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let page = w.session(sid)?.combat.fish_book_page;
    let mask = page_mask(w, sid, page)?;
    let book = book_page(page);
    let Some(b) = book.filter(|_| complete(book, mask)) else {
        w.send(sid, pk::fishbook_reward_result(0xFF));
        return Ok(());
    };
    let k = w.session_pc(sid)?;
    let key = format!("FishBookRwd_{page}");
    let pc = w.pc_mut(k)?;
    if pc.c_int[key.as_str()] != 0 {
        w.send(sid, pk::fishbook_reward_result(0xFE));
        return Ok(());
    }
    pc.c_int[key.as_str()] = 1;
    if b.reward_item != 0 {
        let items = &gd().items.items;
        let mut item = items.new_item(b.reward_item, true);
        if b.reward_count > 1 && item.stackable(items) {
            item.stack = b.reward_count;
        }
        crate::item::add_item(w, k, item, true, false);
    }
    if b.reward_gold > 0 {
        let pc = w.pc_mut(k)?;
        pc.set_gold(pc.gold().saturating_add(i64::from(b.reward_gold)));
        crate::pc::info::send_gold_update(w, sid);
    }
    w.send(sid, pk::fishbook_reward_result(0));
    Ok(())
}
