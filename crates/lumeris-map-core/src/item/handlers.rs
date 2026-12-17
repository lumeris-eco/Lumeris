//! Item packet handlers: drop, pickup, use, repair, lottery boxes and item transforms. Equip and move are in
//! `equip.rs`.

use lumeris_db::actor::{Actor, ActorItem};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{AbnormalStatus, PcRace};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::Item;
use lumeris_db::item::data::ItemType;
use lumeris_db::item::types::{ContainerType, InventoryDeleteResult};
use lumeris_lib::Packet;

use super::equip::{self, end_stealth_keep_hiding};
use super::{ItemCast, add_item, cap, count_item, delete_item, delete_item_id, is_pc, items, player_info, send_item_info, send_pc, sysmsg};
use crate::HResult;
use crate::combat::additions::{end_and_remove, has, remove};
use crate::events::{EffectArg, EventType, MapEventArgs, SkillArg, SkillArgType};
use crate::hooks::hooks;
use crate::ids::SessionId;
use crate::packets::item as pk;
use crate::packets::world::item as pw;
use crate::pc::actor::map_actor;
use crate::world::World;
use crate::world::actors::{drop_actor, insert_actor};
use crate::world::broadcast::{broadcast, send_effect};
use crate::world::ground_item::{drop_on_map, pickup_error};
use crate::world::visibility::can_see;
use crate::world::HandlerKind;

/// Lottery box item ids are `KUJI_BOX_ID0 + n` for n in 1..=`KUJI_NUM_MAX`.
const KUJI_BOX_ID0: u32 = 120_000_000;
const KUJI_NUM_MAX: u32 = 1000;

fn gm_level(w: &World, sid: SessionId) -> u8 {
    w.sessions.get(&sid).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level)
}

/// Handles c-item-drop (0x07D0): drops part or all of a bag stack on the ground.
pub fn on_item_drop(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (slot, count) = pk::parse_drop(p)?;
    let pc = w.session_pc(sid)?;
    // intentional: accounts with an id above 200 get the item id as a debug system message; an empty slot ends
    // the handler here
    if w.sessions.get(&sid).and_then(|s| s.account.as_ref()).is_some_and(|a| a.account_id > 200) {
        let Some(id) = w.pc(pc)?.inventory.get_item(slot).map(|i| i.id) else { return Ok(()) };
        sysmsg(w, pc, &id.to_string());
    }
    end_stealth_keep_hiding(w, pc, true);
    let items = items();
    let Some((item, src)) = w.pc(pc).ok().and_then(|p| Some((p.inventory.get_item(slot)?.clone(), p.inventory.get_container_type(slot))))
    else {
        return Ok(()); // empty slot
    };
    // security: only bag items reach the ground; an equipped item would leave its bonuses and dummies behind.
    // A transformed original (change_mode) stays locked while its product exists, else both could be kept; the
    // product (change_mode2) stays with its maker, as the cancel frees whichever original that character locked
    if !src.is_bag() || item.change_mode || item.change_mode2 {
        return Ok(());
    }
    let count = count.min(item.stack);
    if count == 0 {
        return Ok(()); // never drop a stack-0 copy
    }
    let b = item.base_data(items);
    let trading = crate::social::trade::is_trading(w, sid);
    let err = if b.events == 1 {
        Some(-3)
    } else if trading {
        Some(-8)
    } else if item.rental {
        // "rental items cannot be dropped" (client message 17)
        Some(-17)
    } else if b.no_trade {
        Some(-16)
    } else if b.item_type == ItemType::DEMIC_CHIP {
        Some(-18)
    } else {
        None
    };
    if let Some(e) = err {
        w.send(sid, pw::item_put_error(e));
        return Ok(());
    }
    let mut item = item;
    if b.item_type.is_partner()
        && item.actor_partner_id > 0
        && let Some((lv, rebirth)) = crate::partner::partner::reset_for_transfer(w, item.actor_partner_id)
    {
        item.partner_level = lv;
        item.partner_rebirth = u8::from(rebirth);
        if let Some(stored) = w.pc_mut(pc)?.inventory.get_item_mut(slot) {
            stored.partner_level = lv;
            stored.partner_rebirth = u8::from(rebirth);
        }
    }
    let r = w.pc_mut(pc)?.inventory.delete_item(slot, i32::from(count), items);
    let dropped = match r {
        InventoryDeleteResult::StackUpdated => {
            let rest = w.pc(pc)?.inventory.get_item(slot).map_or(0, |i| i.stack);
            w.send(sid, pw::item_count_update(slot, rest));
            let mut d = item.clone_item();
            d.stack = count;
            d
        }
        InventoryDeleteResult::AllDeleted => {
            w.send(sid, pw::item_delete(slot));
            crate::partner::possession::drop_stale(w, pc);
            item
        }
        InventoryDeleteResult::Error => return Ok(()),
    };
    let (map_id, x, y, char_id, party) = {
        let p = w.pc(pc)?;
        (p.map_id, p.x, p.y, p.char_id, p.party_id)
    };
    let stack = dropped.stack;
    let mut a = ActorItem::new(dropped, items);
    a.owner = Some(pc);
    a.owner_char = Some(char_id);
    a.owner_party = party;
    a.map_id = map_id;
    a.x = x;
    a.y = y;
    let key = insert_actor(w, Actor::Item(Box::new(a)), HandlerKind::Item);
    drop_on_map(w, key, map_id);
    cap(w, pc);
    if let Some(s) = crate::l10n::strings().item_deleted.and_then(|f| crate::l10n::fmt_net(f, &[&b.name, &stack])) {
        sysmsg(w, pc, &s);
    }
    Ok(())
}

/// Online party members of the picker (in party member order), plus the party's roll mode.
fn party_roll(w: &World, pc: ActorKey) -> Option<(Vec<ActorKey>, u8)> {
    crate::social::party::members_online(w, w.pc(pc).ok()?.party_id?)
}

/// Handles c-item-get (0x07E4): picks up a ground item, with the party roll when the party rolls.
pub fn on_item_get(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = pk::parse_get(p)?;
    let pc = w.session_pc(sid)?;
    // the same stealth ends as a drop, but fishing goes on
    end_stealth_keep_hiding(w, pc, false);
    let map_id = w.pc(pc)?.map_id;
    // an actor that is not a ground item is ignored
    let Some(k) = map_actor(w, map_id, id).filter(|&k| matches!(w.resolve(k).map(|a| &a.actor), Some(Actor::Item(_))))
    else {
        return Ok(());
    };
    // security: the picker must see the item (a legit client only picks what it shows), not just share its map
    if !can_see(w, pc, k) {
        return Ok(());
    }
    if let Some(e) = pickup_error(w, k, pc) {
        w.send(sid, pw::item_get_error(id, e));
        return Ok(());
    }
    let Some(Actor::Item(a)) = w.resolve(k).map(|m| &m.actor) else { return Ok(()) };
    let item = a.item.clone();
    let (roll, name) = (a.roll, a.name.clone());
    let items = items();
    let b = item.base_data(items);
    if item.possessioned_actor.is_none() {
        let add_w = b.weight.wrapping_mul(u32::from(item.stack));
        let add_v = b.volume.wrapping_mul(u32::from(item.stack));
        let inv = &w.pc(pc)?.inventory;
        let body = ContainerType::Body;
        if inv.payload(body).wrapping_add(add_w) >= inv.max_payload(body)
            || inv.volume(body).wrapping_add(add_v) >= inv.max_volume(body)
        {
            w.send(sid, pw::item_get_error(id, -10));
            return Ok(());
        }
        let mut winner = pc;
        if let Some((members, roll_mode)) = party_roll(w, pc)
            && (roll || roll_mode == 0)
        {
            let mes = roll || roll_mode != 0;
            let mut max = 0;
            let self_map = w.pc(pc)?.map_id;
            for &m in &members {
                let Ok(mp) = w.pc(m) else { continue };
                if mp.map_id != self_map || !mp.online {
                    continue;
                }
                let mname = mp.name.clone();
                let rate = w.rnd(0, 100);
                if rate > max {
                    winner = m;
                    max = rate;
                }
                if mes {
                    for &o in &members {
                        sysmsg(w, o, &format!("{mname}'s拾取点数为:{rate}"));
                    }
                }
            }
            let wname = w.pc(winner)?.name.clone();
            let a = if mes { "的点数最大，" } else { "" };
            let text = format!("{wname}{a} 获得了物品[{name}]{}个。", item.stack);
            for &o in &members {
                sysmsg(w, o, &text);
            }
        }
        // intentional: the weight check above is the picker's, but the item goes to the roll winner
        let looter = w.resolve(winner).map_or(0, |a| a.actor.actor_id.0);
        if let Some(Actor::Item(a)) = w.resolve_mut(k).map(|m| &mut m.actor) {
            a.looted_by = looter;
        }
        // one step: the ground actor is gone before the item reaches the bag, so it is picked once
        let had_task = w.remove_task(k, "DeleteItem");
        drop_actor(w, k);
        let price = b.price;
        add_item(w, winner, item, true, true);
        crate::partner::partner::rare_item_whisper(w, winner, &b.name, price);
        // intentional: a ground item without its "DeleteItem" task ends the pickup here, so no player info
        // follows; the client sees exactly that
        if !had_task {
            return Ok(());
        }
    } else {
        let occupied = b.equip_slots().iter().any(|s| w.pc(pc).is_ok_and(|p| p.inventory.equipment(*s).is_some()));
        let machina = w.pc(pc).is_ok_and(|p| p.race == PcRace::Dem && p.form == lumeris_db::global::DemForm::Machina);
        if occupied {
            w.send(sid, pw::item_get_error(id, -5));
            return Ok(());
        }
        if machina {
            w.send(sid, pw::item_get_error(id, -16));
            return Ok(());
        }
        let r = equip::check_equip_requirement(w, pc, &item);
        if r < 0 {
            super::equip_result(w, pc, 0xFFFF_FFFF, ContainerType::None, r as i8);
            return Ok(());
        }
        sysmsg(w, pc, "Cannot pick up this item temporarily");
    }
    player_info(w, pc);
    Ok(())
}

/// Handles c-item-use (0x09C4): checks the use, then casts the item or completes it at once.
pub fn on_item_use(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (slot, target, x, y) = pk::parse_use(p)?;
    let pc = w.session_pc(sid)?;
    for n in ["Meditatioon", "Hiding", "fish", "Cloaking", "IAmTree", "Invisible"] {
        end_and_remove(w, pc, n);
    }
    // security: a stack-0 equipment dummy is not an item; using it would act on the real worn item
    let Some(item) = w.pc(pc)?.inventory.get_item(slot).filter(|i| i.stack != 0).cloned() else { return Ok(()) };
    let items = items();
    let b = item.base_data(items);
    let (self_id, map_id, poss) = {
        let p = w.pc(pc)?;
        (p.actor_id.0, p.map_id, p.possession_target)
    };
    let mut arg = SkillArg {
        s_actor: self_id,
        d_actor: target,
        item: Some(item.clone()),
        x,
        y,
        arg_type: SkillArgType::ItemCast,
        inventory_slot: slot,
        ..Default::default()
    };
    let d_actor = map_actor(w, map_id, target);
    // security: the target must be in the user's sight, not just anywhere on the map
    if d_actor.is_some_and(|d| d != pc && !can_see(w, pc, d)) {
        return Ok(());
    }
    if gm_level(w, sid) > 0 {
        sysmsg(w, pc, &format!("IDF{}", item.id));
    }
    use ItemType as T;
    if matches!(b.item_type, T::POTION | T::FOOD) && has(w, pc, "FOODCD") {
        sysmsg(w, pc, "Cannot eat food yet... (30s cooldown)");
        arg.result = -21;
    }
    let poss_key = (poss != 0).then(|| map_actor(w, map_id, poss)).flatten();
    if let Some(pk_) = poss_key {
        if is_pc(w, pk_) {
            if arg.d_actor == self_id {
                arg.d_actor = poss;
            }
        } else {
            arg.result = -21;
        }
    }
    if b.item_type == T::MARIONETTE && arg.result == 0 {
        let p = w.pc(pc)?;
        if p.marionette.is_none() && chrono::Local::now().naive_local() < p.next_marionette_time {
            arg.result = -18;
        }
        if crate::pc::ride_pet(w, p) {
            arg.result = -32;
        }
        if p.possession_target != 0 || !crate::world::actors::possessed_actors(w, pc).is_empty() {
            arg.result = -16;
        }
        if p.race == PcRace::Dem {
            arg.result = -33;
        }
    }
    let poss_pc = poss_key.filter(|&k| is_pc(w, k));
    if let Some(t) = poss_pc
        && arg.result == 0
    {
        let dead = w.actor(t).is_ok_and(|a| a.buff.test(BuffFlag::Dead));
        if dead && !matches!(item.id, 10000604 | 10034104) {
            arg.result = -27;
        }
        if arg.result == 0 && item.id == 10022900 {
            arg.result = -3;
        }
    }
    if let Some(d) = d_actor
        && arg.result == 0
        && !w.actor(d).is_ok_and(|a| a.buff.test(BuffFlag::Dead))
        && matches!(item.id, 10000604 | 10034104)
    {
        arg.result = -23;
    }
    if arg.result == 0 && w.session(sid)?.script.dialog.is_some() {
        arg.result = -7;
    }
    let buff = w.pc(pc)?.buff;
    if arg.result == 0 && buff.test(BuffFlag::Dead) {
        arg.result = -9;
    }
    if arg.result == 0 && buff.test(BuffFlag::GetReadyPossession) {
        arg.result = -3;
    }
    if arg.result == 0 && w.actor_rt(pc)?.tasks.contains_key("ItemCast") {
        arg.result = -19;
    }
    if arg.result != 0 {
        crate::combat::pc_view::on_actor_skill_use(w, sid, pc, Some(&MapEventArgs::Skill(Box::new(arg))));
        return Ok(());
    }
    if b.item_type == T::UNION_FOOD && !crate::partner::partner::on_partner_feed(w, pc, item.slot) {
        return Ok(());
    }
    broadcast(w, EventType::Skill, Some(&MapEventArgs::Skill(Box::new(arg.clone()))), pc, true);
    if b.cast > 0 {
        let cast = i32::try_from(b.cast).unwrap_or(i32::MAX);
        w.add_task(pc, "ItemCast", Box::new(ItemCast { pc, arg }), cast, cast);
    } else {
        on_item_cast_complete(w, pc, arg);
    }
    if has(w, pc, "Cloaking") {
        remove(w, pc, "Cloaking");
    }
    // a possession target that has vanished is skipped
    if let Some(t) = poss_key
        && has(w, t, "Cloaking")
    {
        remove(w, t, "Cloaking");
    }
    Ok(())
}

/// Completes an item use: durability, effects, item skill, marionette, partner items, events and lottery boxes.
pub fn on_item_cast_complete(w: &mut World, pc: ActorKey, mut arg: SkillArg) {
    for n in ["Meditatioon", "Hiding", "fish", "IAmTree", "Cloaking", "Invisible"] {
        end_and_remove(w, pc, n);
    }
    w.remove_task(pc, "ItemCast");
    let Some(id) = arg.item.as_ref().map(|i| i.id) else { return };
    let slot = arg.inventory_slot;
    // security: the item must still be at its slot when the cast completes, else nothing happens, so an item moved
    // or dropped during the cast has no effect.
    let Some(item) = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).filter(|i| i.id == id).cloned() else {
        return;
    };
    let items = items();
    let b = item.base_data(items);
    // security: a Fun BOX opens only from its level on, checked before the box is used up
    if let Some((lv, _)) = fun_box(item.id)
        && w.pc(pc).is_ok_and(|p| p.level() < lv)
    {
        return;
    }
    arg.arg_type = SkillArgType::ItemActive;
    let map_id = w.pc(pc).map_or(0, |p| p.map_id);
    if arg.d_actor != 0xFFFF_FFFF {
        let d = map_actor(w, map_id, arg.d_actor);
        (hooks().skill.item_use)(w, pc, d, &mut arg);
    }
    use ItemType as T;
    if b.usable || matches!(b.item_type, T::POTION | T::SCROLL | T::FREESCROLL) {
        let mut dur = 0;
        if let Ok(p) = w.pc_mut(pc)
            && let Some(i) = p.inventory.get_item_mut(slot)
        {
            i.durability = i.durability.saturating_sub(1);
            dur = i.durability;
        }
        send_item_info(w, pc, slot, true);
        if dur == 0 {
            delete_item(w, pc, slot, 1, true);
        }
    }
    broadcast(w, EventType::Skill, Some(&MapEventArgs::Skill(Box::new(arg.clone()))), pc, true);
    if b.effect_id != 0 {
        let e = MapEventArgs::Effect(EffectArg { actor_id: arg.d_actor, effect_id: b.effect_id, ..Default::default() });
        broadcast(w, EventType::ShowEffect, Some(&e), pc, true);
    }
    if (10047800..=10047852).contains(&item.id) {
        on_item_repair(w, pc, &item);
    } else if b.activate_skill != 0
        && let Some(sid) = w.session_of(pc)
    {
        let c = crate::packets::combat::SkillCast {
            skill_id: b.activate_skill,
            actor_id: arg.d_actor,
            x: arg.x,
            y: arg.y,
            skill_lv: 1,
            // the low 16 bits of a full-range draw
            random: w.rnd_full() as i16,
        };
        // the item skill charges its cost and skips the learned-skill and replay checks
        let _ = crate::combat::skill::skill_cast_request(w, sid, c, true, true);
    }
    if b.abnormal[AbnormalStatus::Poison as usize] == 100 && has(w, pc, "Poison") {
        end_and_remove(w, pc, "Poison");
    }
    if b.item_type == T::MARIONETTE {
        if w.pc(pc).is_ok_and(|p| p.marionette.is_none()) {
            crate::partner::marionette::marionette_activate(w, pc, b.marionette_id, true, true);
        } else {
            if !has(w, pc, "ChangeMarionette") {
                crate::partner::marionette::marionette_deactivate(w, pc);
            } else {
                crate::partner::marionette::marionette_activate(w, pc, b.marionette_id, false, false);
            }
            return;
        }
    }
    let sid = w.session_of(pc);
    if b.item_type == T::UNION_ACTCUBE {
        crate::partner::partner::on_partner_cube_learn(w, pc, item.id);
        return;
    }
    if let Some((_, gifts)) = fun_box(item.id) {
        // the box is not a durability item, so nothing above used it up; take it here unless something already did
        if w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).is_some_and(|i| i.id == item.id) {
            delete_item(w, pc, slot, 1, true);
        }
        for &(id, count) in gifts {
            let mut it = items.new_item(id, true);
            // stackable items go in as one stack, so the chat shows one line per item as in the game
            if it.stackable(items) {
                it.stack = count;
                it.identified = 1;
                add_item(w, pc, it, true, true);
            } else {
                crate::combat::skill_util::give_item(w, pc, id, count, true);
            }
        }
        // each box holds the next one (LV5 -> LV10 ... LV45 -> LV50)
        if item.id < 10073615 {
            crate::combat::skill_util::give_item(w, pc, item.id + 1, 1, true);
        }
        return;
    }
    match b.event_id {
        0 => {}
        90000529 => return crate::partner::partner::on_partner_cube_learn(w, pc, item.id),
        90000671 => {
            if crate::partner::partner::on_ai_slot_release(w, pc) {
                delete_item_id(w, pc, item.id, 1, true);
            }
            return;
        }
        90000551 => {
            if crate::partner::partner::on_custom_ai2_release(w, pc) {
                delete_item_id(w, pc, item.id, 1, true);
            }
            return;
        }
        e => {
            // an event shared by several items reads which one was used (`USED_ITEM`)
            if let Ok(p) = w.pc_mut(pc) {
                p.base.t_int[crate::script::USED_ITEM] = item.id as i32;
            }
            if let Some(s) = sid {
                crate::script::event_activate(w, s, e);
            }
        }
    }
    if item.id > KUJI_BOX_ID0 && item.id <= KUJI_BOX_ID0 + KUJI_NUM_MAX {
        delete_item(w, pc, slot, 1, false);
        kuji_box_open(w, pc, &item);
    }
    if b.item_type == T::GOLEM
        && let Some(s) = sid
    {
        crate::partner::golem::golem_item_use(w, s, item.clone());
    }
}

/// A repair tool was used: sends the bag slots of every item this tool repairs.
pub fn on_item_repair(w: &mut World, pc: ActorKey, tool: &Item) {
    let items = items();
    let Ok(p) = w.pc(pc) else { return };
    let slots: Vec<u32> = p
        .inventory
        .bags_in_slot_order()
        .flat_map(|(_, l)| l.iter())
        .filter(|i| i.base_data(items).repair_item == tool.id)
        .map(|i| i.slot)
        .collect();
    send_pc(w, pc, pk::equip_repair_list(&slots));
}

/// Handles c-item-equip-repair (0x13C0): restores durability to max - 1, lowers max by 1, takes one tool.
pub fn on_item_equip_repair(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = pk::parse_u32(p)?;
    let pc = w.session_pc(sid)?;
    let Some(item) = w.pc(pc)?.inventory.get_item(slot).cloned() else { return Ok(()) };
    let tool = item.base_data(items()).repair_item;
    if count_item(w, pc, tool) == 0 || item.max_durability <= item.durability {
        return Ok(());
    }
    if let Some(i) = w.pc_mut(pc)?.inventory.get_item_mut(slot) {
        i.durability = i.max_durability - 1;
        i.max_durability -= 1;
    }
    let id = w.pc(pc)?.actor_id.0;
    let e = MapEventArgs::Effect(EffectArg { actor_id: id, effect_id: 8043, ..Default::default() });
    crate::world::pc_view::on_show_effect(w, sid, pc, Some(&e));
    send_item_info(w, pc, slot, true);
    delete_item_id(w, pc, tool, 1, true);
    Ok(())
}

/// Opens a lottery box: draws one prize, counts the guaranteed-prize streak and hands out the key on 200 misses.
/// Fun BOX 2 (LV 5..50): its opening level and contents. The item table points every box at event 90000210, which
/// is the Warp Key E pack, so the boxes are opened here instead. Contents and counts are the chat logs of a player
/// who opened every box in July 2014 (blog 「断然！ジニア鯖！」, entries 51-63); the Lv15 talisman counts are from its
/// text, which gives none, so they are 1. Every box but LV50 also holds the next box.
fn fun_box(id: u32) -> Option<(u8, &'static [(u32, u16)])> {
    // military mobile heal / magic / stamina potion
    const POT: [(u32, u16); 3] = [(10000703, 10), (10000711, 10), (10000708, 10)];
    Some(match id {
        10073606 => (
            5,
            &[
                (10031323, 1),
                (10031325, 1),
                (10031326, 1),
                (10031327, 1),
                (10031331, 1), // hair colors
                POT[0],
                POT[1],
                POT[2],
                (16015002, 1),
                (68500167, 15),
                (68500168, 10),
                (68500169, 10),
                (68500106, 1),
            ],
        ),
        10073607 => (
            10,
            &[
                (16000105, 3),
                (16001008, 3),
                (10051011, 1),
                (16019501, 1),
                (16002202, 6),
                (16002302, 6),
                (16002402, 6),
                (16001205, 3),
                (10034600, 5),
                (68500167, 15),
                (68500168, 10),
                (68500169, 10),
            ],
        ),
        10073608 => (
            15,
            &[
                (16000300, 10),
                POT[0],
                POT[1],
                POT[2],
                (68500186, 15),
                (68500188, 10),
                (68500190, 10),
                (65000000, 1),
                (66000000, 1),
            ],
        ),
        10073609 => (
            20,
            &[
                (10067320, 3),
                (16001107, 3),
                (16000002, 1),
                (10034600, 5),
                (68500186, 20),
                (68500188, 15),
                (68500190, 15),
                (10070901, 3),
                (68500106, 1),
            ],
        ),
        10073610 => (
            25,
            &[
                POT[0],
                POT[1],
                POT[2],
                (68500186, 20),
                (68500188, 15),
                (68500190, 15),
                (68500106, 2),
                (16021501, 1),
                (30040000, 1),
                (31080400, 1),
                (31090400, 1),
            ],
        ),
        10073611 => (
            30,
            &[
                (16000106, 3),
                (16001005, 3),
                (16000203, 3),
                (16000002, 1),
                (10034600, 5),
                (68500186, 25),
                (68500188, 20),
                (68500190, 20),
                (68500106, 2),
                (10070901, 3),
                (31110000, 1),
                (31130000, 1),
            ],
        ),
        10073612 => (
            35,
            &[
                POT[0],
                POT[1],
                POT[2],
                (68500186, 25),
                (68500188, 20),
                (68500190, 20),
                (68500118, 3),
                (65000100, 1),
                (66000100, 1),
                (31130400, 1),
                (31130600, 1),
                (10048005, 5),
            ],
        ),
        10073613 => (
            40,
            &[
                (10067320, 3),
                (16000002, 1),
                (10034600, 5),
                (68500187, 40),
                (68500189, 20),
                (68500191, 20),
                (68400024, 1),
                (68400044, 1),
                (68400064, 1),
                (68500118, 4),
            ],
        ),
        10073614 => (
            45,
            &[
                (16002202, 6),
                (16002302, 6),
                (16002402, 6),
                POT[0],
                POT[1],
                POT[2],
                (68500187, 40),
                (68500189, 20),
                (68500191, 20),
                (68500127, 5),
                (16021501, 1),
                (31131100, 1),
            ],
        ),
        10073615 => (
            50,
            &[
                (10074809, 1),
                (16000002, 1),
                (10034600, 5),
                (68500187, 50),
                (68500189, 25),
                (68500191, 25),
                (68500127, 3),
                (16021501, 1),
                (68500139, 5),
                (65000200, 1),
                (66000200, 1),
                (16004302, 1),
                (68310328, 1),
            ],
        ),
        _ => return None,
    })
}

pub fn kuji_box_open(w: &mut World, pc: ActorKey, kuji_box: &Item) {
    let Some(list) = gd().items.kuji.get(kuji_box.id - KUJI_BOX_ID0).filter(|l| !l.is_empty()) else { return };
    // intentional: the box's rare rank always comes from the first entry
    let rare = list[0].rank;
    let mut cum = Vec::with_capacity(list.len());
    let mut sum = 0i32;
    for k in list {
        sum = sum.saturating_add(k.rate);
        cum.push(sum);
    }
    send_effect(w, pc, 8056);
    let ran = w.rnd(0, sum);
    let i = kuji_pick(&cum, ran);
    let Some(k) = list.get(i) else { return };
    let Ok(p) = w.pc_mut(pc) else { return };
    let mut texts = Vec::new();
    let mut gifts = Vec::new();
    let mut title = false;
    match k.rank {
        1 => {
            p.a_int["SSSGuaranteedCount"] = 0;
            texts.push("Lucky you!".to_owned());
        }
        2 | 3 => {
            p.a_int["SSGuaranteedCount"] = 0;
            texts.push("So lucky!".to_owned());
        }
        _ => {
            let (key, prize, keyname, gift) = match rare {
                1 => ("SSSGuaranteedCount", "SSS prize", "Rainbow Key", 950000032),
                2 | 3 => ("SSGuaranteedCount", "SS/S prize", "Gold Key", 950000031),
                _ => ("", "", "", 0),
            };
            if !key.is_empty() {
                p.a_int[key] = p.a_int[key].wrapping_add(1);
                let n = p.a_int[key];
                texts.push(format!(
                    "If you don't get {prize} in 200 consecutive tries, you will receive a {keyname}. Current count: {n}/200"
                ));
                if n >= 200 {
                    let acc = format!("{key}Accum");
                    p.a_int[acc.as_str()] = p.a_int[acc.as_str()].wrapping_add(1);
                    p.a_int[key] = 0;
                    texts.push(format!("You received a {keyname} after 200 consecutive tries without {prize}."));
                    gifts.push(gift);
                    title = rare != 1;
                }
            }
        }
    }
    for t in texts {
        sysmsg(w, pc, &t);
    }
    for g in gifts {
        add_item(w, pc, items().new_item(g, true), true, true);
    }
    if title {
        crate::pc::actor::title_process(w, pc, 8, 1);
    }
    add_item(w, pc, items().new_item(k.item_id, true), true, true);
}

/// The first index with `ran <= cum[i]` (entry 0 wins `ran == cum[0]`).
pub fn kuji_pick(cum: &[i32], ran: i32) -> usize {
    cum.iter().position(|&c| ran <= c).unwrap_or(cum.len())
}

/// The product of an item transform, with stats derived from the source item.
pub fn change_product(src: &lumeris_db::item::ItemData, product: u32, durability: u16) -> Item {
    let mut n = items().new_item(product, true);
    n.refine = 1;
    n.durability = durability;
    let s = |x: i32| x as i16;
    let base = i32::from(src.atk1) + i32::from(src.matk);
    let (str_, mag, int) = (i32::from(src.str), i32::from(src.mag), i32::from(src.int));
    let st = &mut n.stats;
    st[15] = s(base); // HP
    st[1] = s(i32::from(src.atk1) + str_ * 30);
    st[2] = s(i32::from(src.atk2) + str_ * 30);
    st[3] = s(i32::from(src.atk3) + str_ * 30);
    st[20] = s(i32::from(src.matk) + mag * 30);
    st[9] = s(i32::from(src.def) + int * 30 + str_ * 20);
    st[21] = s(i32::from(src.mdef) + int * 20 + mag * 30);
    st[11] = s(base); // hit critical
    st[5] = s(base); // avoid magic
    st[4] = s(base + 3); // avoid critical
    st[6] = s(base + 1); // avoid melee
    st[7] = s(base + 2); // avoid ranged
    st[12] = s(base + 4); // hit magic
    st[13] = s(base + 5); // hit melee
    st[14] = s(base + 6); // hit ranged
    n.change_mode2 = true;
    n
}

/// The persisted character variable (`c_int`) that marks transform condition flag `flag` as unlocked.
pub fn transform_flag_key(flag: u16) -> String {
    format!("ItemTransform_{flag:04x}")
}

/// Handles c-item-change (0x1EBE): locks the original in its bag and adds the transform product.
pub fn on_item_change(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (change_id, slot) = pk::parse_item_change(p)?;
    let pc = w.session_pc(sid)?;
    // security: a stack-0 equipment dummy would give a second product for one worn item
    let Some(item) = w.pc(pc)?.inventory.get_item(slot).filter(|i| i.stack != 0).cloned() else {
        w.send(sid, pk::item_change_result(-1));
        return Ok(());
    };
    let Some(tr) = gd().items.transforms.get(change_id) else {
        if gm_level(w, sid) >= 200 {
            sysmsg(w, pc, "Error! ChangeID not found!");
        }
        w.send(sid, pk::item_change_result(-1));
        return Ok(());
    };
    // security: the item must be one of the transform's materials, and in a bag (the original is then locked there
    // until the cancel); no other item turns into a product
    let wrong = !tr.stuffs.contains(&item.id) || !w.pc(pc)?.inventory.get_container_type(slot).is_bag();
    // security: one transform at a time. The cancel unlocks the first locked original (`get_item2`), so with two
    // active, giving one product away and cancelling the other would free the wrong original.
    let busy = w.pc(pc)?.inventory.get_item2().is_some();
    // security: a gated transform needs its condition flag unlocked on this character (an unlock item's script)
    let locked = tr.cond_flag.is_some_and(|f| w.pc(pc).map_or(true, |p| p.c_int[transform_flag_key(f).as_str()] == 0));
    if item.change_mode || item.change_mode2 || wrong || busy || locked {
        w.send(sid, pk::item_change_result(-1));
        return Ok(());
    }
    let items = items();
    let (b, container) = {
        let p = w.pc_mut(pc)?;
        let c = p.inventory.get_container_type(slot);
        let Some(i) = p.inventory.get_item_mut(slot) else { return Ok(()) };
        i.change_mode = true;
        (i.base_data(items), c)
    };
    crate::combat::skill::send_heart_skill_list(w, sid);
    let shown = w.pc(pc)?.inventory.get_item(slot).cloned().unwrap_or(item.clone());
    w.send(sid, pk::item_info(slot, container, &shown, items));
    add_item(w, pc, change_product(b, tr.product, item.durability), false, true);
    sysmsg(w, pc, &format!("{}已成功轉換。", b.name));
    Ok(())
}

/// Handles c-item-change-cancel (0x1EC0): removes the product and unlocks the original.
pub fn on_item_change_cancel(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = pk::parse_u32(p)?;
    let pc = w.session_pc(sid)?;
    let inv = &w.pc(pc)?.inventory;
    // without either item nothing happens. security: the slot must hold a transform product, else any item would
    // "cancel" while the product is kept.
    // security: a stack-0 dummy of a worn product is not the product; cancelling through it would keep the product
    let Some(pet) = inv.get_item(slot).filter(|i| i.change_mode2 && i.stack > 0).cloned() else { return Ok(()) };
    let Some(orig) = inv.get_item2().map(|i| i.slot) else { return Ok(()) };
    if let Some(o) = w.pc_mut(pc)?.inventory.get_item_mut(orig) {
        o.durability = pet.durability;
        o.change_mode = false;
    }
    send_item_info(w, pc, orig, true);
    delete_item(w, pc, pet.slot, 1, false);
    sysmsg(w, pc, &format!("{}已轉換原始的狀態。", pet.base_data(items()).name));
    Ok(())
}

/// Handles c-item-move (0x09E2).
pub fn on_item_move(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (slot, target, count) = pk::parse_move(p)?;
    let pc = w.session_pc(sid)?;
    equip::on_item_move(w, pc, slot, target, count, false);
    Ok(())
}

/// Handles c-item-equip (0x09E7).
pub fn on_item_equip(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = pk::parse_equip(p)?;
    let pc = w.session_pc(sid)?;
    equip::equip(w, pc, slot);
    Ok(())
}

/// Handles c-item-change-slot (0x09EA): accepted, nothing to do.
pub fn on_item_change_slot(_w: &mut World, _sid: SessionId, _p: &mut Packet) -> HResult {
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn fun_box_levels_follow_the_item_name() {
        let lv = |id| super::fun_box(id).map(|(lv, _)| lv);
        assert_eq!((lv(10073606), lv(10073607), lv(10073610), lv(10073615)), (Some(5), Some(10), Some(25), Some(50)));
        assert_eq!((lv(10073605), lv(10073616)), (None, None));
    }
}
