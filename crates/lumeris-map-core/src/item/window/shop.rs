//! NPC shop and synthese: buying, selling, and crafting from synthese recipes.

use lumeris_db::actor::ActorPc;
use lumeris_db::data::gd;
use lumeris_db::econ::shop::ShopType;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::ContainerType;
use lumeris_lib::Packet;

use super::{ShopWindow, cap, gold, run_alive, set_gold, state};
use crate::HResult;
use crate::ids::SessionId;
use crate::packets::item_window as P;
use crate::script::pending::{Pending, resolve_pending};
use crate::world::World;

/// The open shop window, if its opener still runs.
fn window(w: &World, sid: SessionId) -> Option<ShopWindow> {
    let win = w.sessions.get(&sid)?.item_window.shop.clone()?;
    run_alive(w, sid, Some(win.run)).then_some(win)
}

/// Wallet kinds: 0 Gold, 1 CP, 2 ECoin.
fn wallet(w: &World, pc: ActorKey, kind: u8) -> i64 {
    w.pc(pc).map_or(0, |p| match kind {
        0 => p.gold(),
        1 => i64::from(p.cp()),
        _ => i64::from(p.ecoin()),
    })
}

fn set_wallet(w: &mut World, pc: ActorKey, kind: u8, v: i64) {
    let Ok(p) = w.pc_mut(pc) else { return };
    let v32 = u32::try_from(v.max(0)).unwrap_or(u32::MAX);
    match kind {
        0 => p.set_gold(v),
        1 => p.set_cp(v32),
        _ => p.set_ecoin(v32),
    }
}

/// Handles c-npc-shop-buy (0x0602).
pub fn on_npc_shop_buy(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let goods = P::parse_shop(p)?;
    let pc = w.session_pc(sid)?;
    if w.pc(pc)?.hp == 0 {
        return Ok(());
    }
    // security: buying needs an open buy window of the live dialog run; a running event alone is not enough.
    let Some(win) = window(w, sid).filter(|win| !win.sell) else { return Ok(()) };
    let items = &gd().items.items;
    let shop = win.shop.and_then(|id| gd().econ.npc_shops.get(id)).filter(|_| !goods.is_empty());
    let (kind, list, factor, event): (u8, &[u32], f32, bool) = if let Some(shop) = shop {
        let kind = match shop.shop_type {
            ShopType::None => 0,
            ShopType::Cp => 1,
            ShopType::ECoin => 2,
            ShopType::Unknown => 3,
        };
        let buyrate = if kind == 0 { i64::from(w.pc(pc)?.status.buy_rate) } else { 0 };
        (kind, &shop.goods, (i64::from(shop.sell_rate) + buyrate) as f32 / 200.0, false)
    } else if w.session(sid)?.script.current_event.is_some() {
        // a "ShopType" outside 0..=2 is refused; it would otherwise buy for free.
        let Ok(kind @ 0..=2) = u8::try_from(w.pc(pc)?.t_int["ShopType"]) else { return Ok(()) };
        (kind, &win.goods, win.rate as f32 / 1000.0, true)
    } else {
        return Ok(());
    };
    // a negative float price saturates to 0 on the `as u32` cast, then becomes 1. security: a negative event-mode
    // i32 price would pay the player, so every unit price is at least 1.
    let unit = |price: u32| {
        let v = price as f32 * factor;
        i64::from(if event { (v as i32).max(1) as u32 } else { (v as u32).max(1) })
    };
    // the wallet stays i64, so balances above u32::MAX are never truncated.
    let mut bal = if kind == 3 { 0 } else { wallet(w, pc, kind) };
    for (id, count) in goods {
        if !list.contains(&id) {
            continue;
        }
        // intentional: counts are truncated to u16, as the client sees them. Count 0 adds no stack-0 item.
        let stack = count as u16;
        if stack == 0 {
            continue;
        }
        let mut item = items.new_item(id, true);
        item.stack = stack;
        // overflow: unit price times stack is computed in i64 and cannot overflow.
        let price = unit(items.base(item.id).price) * i64::from(stack);
        // security: with bag and warehouse full nothing more is bought, so rows cannot grow the inventory blob
        let full = w.pc(pc).is_ok_and(|p| crate::item::bag_full(p) && crate::item::ware_full(p));
        if bal >= price && !full {
            bal -= price;
            crate::item::add_item(w, pc, item, true, true);
        }
    }
    if kind != 3 {
        set_wallet(w, pc, kind, bal);
    }
    cap(w, sid, pc);
    Ok(())
}

/// Handles c-npc-shop-sell (0x0604).
pub fn on_npc_shop_sell(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let goods = P::parse_shop(p)?;
    let pc = w.session_pc(sid)?;
    let Some(win) = window(w, sid) else { return Ok(()) };
    if win.shop.is_none() && w.session(sid)?.script.current_event.is_none() {
        return Ok(());
    }
    let sell_rate = (10 + i32::from(w.pc(pc)?.status.sell_rate)) as f32 / 100.0;
    let mut total: i64 = 0;
    let mut seen = Vec::new();
    for (slot, count) in goods {
        // security: each slot once per packet
        if seen.contains(&slot) {
            continue;
        }
        seen.push(slot);
        // a missing slot is skipped; earlier sales in the packet are still paid.
        let Some(item) = w.pc(pc)?.inventory.get_item(slot).cloned() else { continue };
        // security: only bag items, never a transformed original (change_mode) or an item offered in a trade
        let inv = &w.pc(pc)?.inventory;
        if item.change_mode || !inv.get_container_type(slot).is_bag() || crate::social::trade::is_trading(w, sid) {
            continue;
        }
        // clamped to the stack, so no mode pays for more than is deleted.
        let count = count.min(u32::from(item.stack));
        if count == 0 {
            continue;
        }
        // overflow: a row whose `price * count` overflows u32 is skipped.
        if gd().items.items.base(item.id).price.checked_mul(count).is_none() {
            continue;
        }
        // security: paid only for what really left the bag
        let removed = crate::item::delete_item(w, pc, slot, count as u16, true);
        let raw = gd().items.items.base(item.id).price * u32::from(removed);
        total += i64::from((raw as f32 * sell_rate) as u32);
    }
    let g = gold(w, pc);
    set_gold(w, pc, g + total);
    cap(w, sid, pc);
    Ok(())
}

/// Handles c-npc-shop-close (0x0605): ends the script's shop wait.
pub fn on_npc_shop_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    resolve_pending(w, sid, |p| match p {
        Pending::Shop(tx) => {
            let _ = tx.send(());
            Ok(())
        }
        p => Err(p),
    });
    Ok(())
}

/// Handles c-npc-synthese (0x13B6): collects the chosen (recipe, count) pairs.
pub fn on_npc_synthese(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let pairs = P::parse_synthese(p)?;
    // nothing happens without an open window. Each id once, first wins. security: only known recipes are kept, so
    // repeated packets cannot grow the list without bound.
    let Some(acc) = state(w, sid).and_then(|s| s.synthese.as_mut()) else { return Ok(()) };
    for (id, n) in pairs {
        if gd().econ.synthese.get(id).is_some() && !acc.iter().any(|(i, _)| *i == id) {
            acc.push((id, n));
        }
    }
    Ok(())
}

/// Handles c-npc-synthese-finish (0x13B9): hands the collected pairs to the waiting script.
pub fn on_npc_synthese_finish(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let Some(items) = state(w, sid).and_then(|s| s.synthese.take()) else { return Ok(()) };
    resolve_pending(w, sid, |p| match p {
        Pending::Synthese(tx) => {
            let _ = tx.send(items);
            Ok(())
        }
        p => Err(p),
    });
    Ok(())
}

/// Total stack of `id` in the four bags (the materials a synthese may take).
fn bag_total(w: &World, pc: ActorKey, id: u32) -> u32 {
    let Ok(p) = w.pc(pc) else { return 0 };
    [ContainerType::Body, ContainerType::RightBag, ContainerType::LeftBag, ContainerType::BackBag]
        .into_iter()
        .flat_map(|c| p.inventory.get_container(c).iter())
        // security: a locked transform original is never consumed (get_item_by skips it), so it must not count
        .filter(|i| i.id == id && !i.change_mode)
        .map(|i| u32::from(i.stack))
        .sum()
}

/// Gives `count` of item `id` with `pict_id`: one stack if stackable, else `count` single items; then sends the
/// inventory.
fn give_item(w: &mut World, pc: ActorKey, id: u32, count: u16, pict_id: u32) {
    let items = &gd().items.items;
    let mut item = items.new_item(id, true);
    item.pict_id = pict_id;
    if item.stackable(items) {
        item.stack = count;
        crate::item::add_item(w, pc, item, true, true);
    } else {
        for _ in 0..count {
            crate::item::add_item(w, pc, item.clone(), true, true);
        }
    }
    crate::item::send_items(w, pc);
}

/// security: a recipe is craftable only from its own skill's window, up to that skill level.
pub fn synthese_allowed(id: u32, skill_id: u16, skill_lv: u8) -> bool {
    gd().econ.synthese.get(id).is_some_and(|i| i.skill_id == skill_id && i.skill_lv <= skill_lv)
}

/// The product a failed synthese gives; drawing it does not count as making the recipe.
const FAILURE_COMPOUND: u32 = 10001250;

/// Made-recipe record: recipe `id` is bit `(id-1) % 32` of the character mask var `Recipe{(id-1) / 32}`, so it is
/// saved with the character and needs no book.
fn recipe_bit(id: u32) -> (String, i32) {
    let i = id.saturating_sub(1);
    (format!("Recipe{}", i / 32), (1u32 << (i % 32)) as i32)
}

/// Marks recipe `id` made; true when it was not yet.
pub fn record_recipe(p: &mut ActorPc, id: u32) -> bool {
    let (k, bit) = recipe_bit(id);
    if id == 0 || p.c_mask.test(&k, bit) {
        return false;
    }
    p.c_mask.set_value(&k, bit, true);
    true
}

/// The record as the words of the client record packet, enough to cover every known recipe.
pub fn recipe_words(p: &ActorPc) -> Vec<u64> {
    let max = gd().econ.synthese.recipes.rows().iter().map(|r| r.id).max().unwrap_or(0);
    let half = |n: u32| u64::from(p.c_mask.get(&format!("Recipe{n}")).value as u32);
    (0..max.div_ceil(64)).map(|i| half(2 * i) | half(2 * i + 1) << 32).collect()
}

/// Crafts the chosen recipes, `n` copies each; `no_money` skips the gold cost.
pub fn craft(w: &mut World, pc: ActorKey, chosen: &[(u32, u16)], no_money: bool) {
    let mut sketch = false;
    let mut mob_id = 0;
    for &(syn_id, n) in chosen {
        let Some(info) = gd().econ.synthese.get(syn_id) else { continue };
        let need = |c: u16| u32::from(c) * u32::from(n);
        // materials (totals per id) and gold are checked first and consumed only when the recipe runs, so a short
        // recipe or missing gold eats nothing.
        let mut needs: Vec<(u32, u32)> = Vec::new();
        for m in info.materials.iter().filter(|m| m.count > 0) {
            match needs.iter_mut().find(|(id, _)| *id == m.item_id) {
                // overflow: 4 x u16 x u16 can wrap u32 and pass the check with too few materials, so it saturates.
                Some(e) => e.1 = e.1.saturating_add(need(m.count)),
                None => needs.push((m.item_id, need(m.count))),
            }
        }
        let have = needs.iter().all(|&(id, c)| bag_total(w, pc, id) >= c);
        // the recipe gold is charged once per order, whatever the number of copies
        let cost = i64::from(info.gold);
        if n == 0 || !have || !(no_money || gold(w, pc) >= cost) {
            continue;
        }
        let mut short = false;
        for m in info.materials.iter().filter(|m| m.count > 0) {
            let mut got = 0;
            while got < need(m.count) {
                let take = super::count_item(w, pc, m.item_id).min(need(m.count) - got);
                if take == 0 {
                    break;
                }
                sketch |= m.item_id == 10020758;
                let it = crate::item::delete_item_id(w, pc, m.item_id, take as u16, true);
                if let Some(it) = it.filter(|_| sketch && mob_id == 0) {
                    mob_id = it.pict_id;
                }
                got += take;
            }
            short |= got < need(m.count);
        }
        // security: a material that could not be taken makes nothing
        if short {
            continue;
        }
        let sum = info.products.iter().map(|p| p.rate).fold(0u32, u32::saturating_add);
        let mut result: Vec<(u32, u32, u32)> = Vec::new();
        // the draw covers 0..sum, so every draw lands on exactly one product; a table with no rates makes nothing
        for _ in 0..if sum == 0 { 0 } else { n } {
            let ran = u32::try_from(w.rnd(0, i32::try_from(sum - 1).unwrap_or(i32::MAX))).unwrap_or(0);
            let mut base = 0u32;
            for p in &info.products {
                if (base..base.saturating_add(p.rate)).contains(&ran) {
                    let mob = if sketch && mob_id != 0 { mob_id } else { 0 };
                    match result.iter_mut().find(|r| r.0 == p.item_id) {
                        Some(r) => r.1 += u32::from(p.count),
                        None => result.push((p.item_id, u32::from(p.count), mob)),
                    }
                }
                base = base.saturating_add(p.rate);
            }
        }
        if !no_money {
            let g = gold(w, pc);
            set_gold(w, pc, g - cost);
        }
        // guess: only a real product counts as made; a run that drew only the failure compound leaves no star
        let made = result.iter().any(|r| r.0 != FAILURE_COMPOUND);
        for (id, count, mob) in result {
            give_item(w, pc, id, count as u16, mob);
        }
        if made && w.pc_mut(pc).is_ok_and(|p| record_recipe(p, syn_id)) {
            let words = w.pc(pc).map(recipe_words).unwrap_or_default();
            if let Some(sid) = w.session_of(pc) {
                w.send(sid, P::recipe_record(&words));
            }
        }
    }
}
