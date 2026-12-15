//! Player and partner possession.

use lumeris_db::actor::{Actor, ActorItem};
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{DemForm, PcRace, PossessionPosition as Pos};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_lib::Packet;

use super::{items, pc_calc};
use crate::HResult;
use crate::events::{EventType, MapEventArgs, PossessionArg};
use crate::ids::SessionId;
use crate::packets::partner as pk;
use crate::world::actors::possessed_actors;
use crate::world::broadcast::broadcast;
use crate::world::{HandlerKind, World};

/// The equip slot a possession position takes.
pub fn equip_slot(pos: Pos) -> Option<EquipSlot> {
    Some(match pos {
        Pos::Chest => EquipSlot::UpperBody,
        Pos::LeftHand => EquipSlot::LeftHand,
        Pos::Neck => EquipSlot::ChestAcce,
        Pos::RightHand => EquipSlot::RightHand,
        Pos::None => return None,
    })
}

fn pos_of(b: u8) -> Pos {
    Pos::from_u8(b).unwrap_or(Pos::None)
}

fn xy_dir(w: &World, k: ActorKey) -> (u8, u8, u8) {
    let Some(a) = w.resolve(k) else {
        return (0, 0, 0);
    };
    let (w8, h8) = w
        .maps
        .get(&a.actor.map_id)
        .map_or((256, 256), |m| (m.info.width, m.info.height));
    (
        lumeris_db::global::pos_x16to8(a.actor.x, w8),
        lumeris_db::global::pos_y16to8(a.actor.y, h8),
        (a.actor.dir / 45) as u8,
    )
}

fn script_running(w: &World, k: ActorKey) -> bool {
    w.session_of(k)
        .and_then(|s| w.session(s).ok())
        .is_some_and(|s| s.script.current_event.is_some())
}

/// Checks whether `me` may possess `target` at `pos`; `Some(result)` is the result code to send. `target == None` is
/// a missing actor: only the first two checks run, then `None` (nothing sent).
pub fn test_position(w: &World, me: ActorKey, target: Option<ActorKey>, pos: Pos) -> Option<i32> {
    let m = w.pc(me).ok()?;
    if m.possession_target != 0 {
        return Some(-1);
    }
    if !possessed_actors(w, me).is_empty() || !m.possession_partner_item_slot.is_empty() {
        return Some(-2);
    }
    let t = w.pc(target?).ok()?;
    let target = target?;
    let fishing = t.buff.test(BuffFlag::FishingState);
    let Some(item) = equip_slot(pos).and_then(|s| t.inventory.equipment(s)) else {
        return Some(if pos == Pos::RightHand && fishing {
            -15
        } else {
            -5
        });
    };
    if item.stack == 0 {
        return Some(-5);
    }
    if item.possessioned_actor.is_some() {
        return Some(-6);
    }
    if matches!(
        item.base_data(items()).item_type,
        ItemType::CARD | ItemType::THROW | ItemType::ARROW | ItemType::BULLET
    ) {
        return Some(-7);
    }
    if possessed_actors(w, target).len() >= 3 {
        return Some(-8);
    }
    use BuffFlag as B;
    let bad = [
        B::Confused,
        B::Frozen,
        B::Paralysis,
        B::Sleep,
        B::Stone,
        B::Stun,
    ]
    .iter()
    .any(|&f| m.buff.test(f));
    if m.marionette.is_some() || t.marionette.is_some() || bad {
        return Some(-15);
    }
    if t.possession_target != 0 {
        return Some(-16);
    }
    if t.buff.test(B::GetReadyPossession) {
        return Some(-17);
    }
    if t.buff.test(B::Dead) {
        return Some(-18);
    }
    if script_running(w, me) || script_running(w, target) || fishing {
        return Some(-19);
    }
    if w.actor_rt(me)
        .is_ok_and(|rt| rt.tasks.contains_key("ItemCast"))
    {
        return Some(-19);
    }
    if m.map_id != t.map_id {
        return Some(-20);
    }
    if (i32::from(m.x) - i32::from(t.x)).abs() > 300
        || (i32::from(m.y) - i32::from(t.y)).abs() > 300
    {
        return Some(-21);
    }
    if !t.can_possession {
        return Some(-22);
    }
    if m.pet
        .and_then(|p| w.resolve(p))
        .is_some_and(|p| matches!(&p.actor, Actor::Pet(x) if x.ride))
    {
        return Some(-27);
    }
    if m.buff.test(B::Dead) || m.race == PcRace::Dem {
        return Some(-29);
    }
    if t.race == PcRace::Dem && t.form == DemForm::Machina {
        return Some(-31);
    }
    Some(pos as i32)
}

/// Handles the possession request (0x177A).
pub fn on_possession_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (target_id, pos, comment) = pk::parse_possession_request(p)?;
    let me = w.session_pc(sid)?;
    let pos = pos_of(pos);
    let my_id = w.pc(me)?.actor_id.0;
    let map = w.pc(me)?.map_id;
    let target = w
        .maps
        .get(&map)
        .and_then(|m| m.actors_by_id.get(&lumeris_db::ids::ActorId(target_id)))
        .copied();
    // a non-PC target sends nothing
    if target.is_some_and(|t| w.pc(t).is_err()) {
        return Ok(());
    }
    let Some(r) = test_position(w, me, target, pos) else {
        return Ok(());
    };
    if r < 0 {
        w.send(sid, pk::possession_result(my_id, 0xFFFF_FFFF, r));
        return Ok(());
    }
    if let Some(a) = w.resolve_mut(me) {
        a.actor.buff.set(BuffFlag::GetReadyPossession, true);
    }
    broadcast(w, EventType::BuffChange, None, me, true);
    // the TranceSpdUp passive's value shortens the cast
    let reduce = crate::combat::additions::variable(w, me, "TranceSpdUp", "TranceSpdUp").unwrap_or(0);
    // a second request while the task runs keeps the first task (after BUFF_CHANGE)
    if !super::tasks::start_possession(w, me, target, pos, comment, reduce) {
        return Ok(());
    }
    if let Some(skill) = lumeris_db::data::gd().skills.get_skill(950, 1) {
        let (x, y, _) = xy_dir(w, me);
        let arg = crate::events::SkillArg {
            arg_type: crate::events::SkillArgType::Active,
            s_actor: my_id,
            d_actor: my_id,
            affected_actors: vec![me],
            skill: Some(skill),
            x,
            y,
            hp: vec![0],
            mp: vec![0],
            sp: vec![0],
            flag: vec![0],
            ..Default::default()
        };
        broadcast(
            w,
            EventType::Skill,
            Some(&MapEventArgs::Skill(Box::new(arg))),
            me,
            true,
        );
    }
    Ok(())
}

/// Completes a possession, called from the possession task. A target that left sends -20.
pub(crate) fn perform(
    w: &mut World,
    me: ActorKey,
    target: Option<ActorKey>,
    pos: Pos,
    comment: &str,
) {
    let Some(sid) = w.session_of(me) else { return };
    let Ok(my_id) = w.pc(me).map(|p| p.actor_id.0) else {
        return;
    };
    let r = match target.filter(|&t| w.pc(t).is_ok()) {
        None => -20,
        Some(t) => test_position(w, me, Some(t), pos).unwrap_or(-20),
    };
    let Some(target) = target.filter(|_| r >= 0) else {
        w.send(sid, pk::possession_result(my_id, 0xFFFF_FFFF, r));
        return;
    };
    let to = w.pc(target).map_or(0, |p| p.actor_id.0);
    let arg = PossessionArg {
        from_id: my_id,
        to_id: to,
        result: r,
        comment: comment.to_owned(),
        cancel: false,
        x: 0,
        y: 0,
        dir: 0,
    };
    broadcast(
        w,
        EventType::Possession,
        Some(&MapEventArgs::Possession(arg)),
        me,
        true,
    );
    let s = crate::l10n::strings();
    let name = match pos {
        Pos::RightHand => s.possession_right,
        Pos::LeftHand => s.possession_left,
        Pos::Neck => s.possession_neck,
        _ => s.possession_armor,
    };
    let msg = s
        .possession_done
        .map(|t| super::fmt(t, &[&name.unwrap_or("")]));
    if let Some(m) = &msg {
        super::sys(w, sid, m);
    }
    let my_char = w.pc(me).map(|p| p.char_id).ok();
    let target_id = if target == me {
        item_add(w, me, pos, comment).map_or(0, |k| k.id.0)
    } else {
        if let Some(m) = &msg {
            super::sys_pc(w, target, m);
        }
        if let Some(it) =
            equip_slot(pos).and_then(|s| w.pc_mut(target).ok()?.inventory.equipment_mut(s))
        {
            it.possessioned_actor = my_char;
        }
        to
    };
    if let Ok(p) = w.pc_mut(me) {
        p.possession_target = target_id;
        p.possession_position = pos;
    }
    super::tasks::start_possession_recover(w, me);
    (crate::hooks::hooks().skill.cast_passive_skills)(w, me);
    pc_calc(w, me, true);
    pc_calc(w, target, true);
}

/// The equipment at `pos` becomes an item actor at the PC.
fn item_add(w: &mut World, pc: ActorKey, pos: Pos, comment: &str) -> Option<ActorKey> {
    let p = w.pc_mut(pc).ok()?;
    let ch = p.char_id;
    let (map, x, y) = (p.map_id, p.x, p.y);
    let it = p.inventory.equipment_mut(equip_slot(pos)?)?;
    it.possessioned_actor = Some(ch);
    it.possession_owner = Some(ch);
    let item = it.clone();
    let mut a = ActorItem::new(item, items());
    (a.comment, a.owner_char) = (comment.to_owned(), Some(ch));
    (a.base.map_id, a.base.x, a.base.y) = (map, x, y);
    let k = crate::world::actors::insert_actor(w, Actor::Item(Box::new(a)), HandlerKind::Item);
    if !crate::world::actors::register_actor(w, k, map) {
        crate::world::actors::drop_actor(w, k);
        return None;
    }
    let k = crate::world::actors::current_key(w, k)?;
    crate::world::visibility::on_actor_visibility_change(w, k);
    Some(k)
}

/// Queues the PC's character row (no items, no account).
fn save_pc(w: &mut World, k: ActorKey) {
    let Ok(p) = w.pc(k) else { return };
    let scope = lumeris_db::persist::SaveScope { item_info: false, full_info: false };
    let save = lumeris_db::persist::CharSave::capture(p, scope, &lumeris_db::gd().maps);
    w.db.push(crate::db_writer::DbJob::SaveChar(Box::new(save), None));
}

/// A possessor whose borrowed item left its host falls back to the ground as an item actor of its own equipment.
fn redrop(w: &mut World, possessor: ActorKey, pos: Pos) {
    let id = item_add(w, possessor, pos, "").map_or(0, |k| k.id.0);
    if let Ok(p) = w.pc_mut(possessor) {
        p.possession_target = id;
    }
    save_pc(w, possessor);
}

/// Host logout: every possessor of `host`'s equipment, online or not, is released. A borrowed item leaves the host
/// and its possessor falls back to the ground; an online possessor gets the cancel and a recalc; an offline one
/// leaves the world (saved), so no ghost keeps pointing at the host's freed actor id.
pub(crate) fn release_on_host_logout(w: &mut World, host: ActorKey) {
    let Ok(host_char) = w.pc(host).map(|h| h.char_id) else { return };
    for i in crate::status_calc::possessed_actors(w, host) {
        // the host's own dropped item names the host itself; that possession stays
        if i == host {
            continue;
        }
        let Ok(p) = w.pc(i) else { continue };
        let (pos, online, iid) = (p.possession_position, p.online, p.actor_id.0);
        let held = equip_slot(pos)
            .and_then(|s| w.pc(host).ok()?.inventory.equipment(s))
            .map(|it| (it.slot, it.possession_owner));
        if let Some((slot, Some(owner))) = held
            && owner != host_char
        {
            redrop(w, i, pos);
            crate::item::delete_item(w, host, slot, 1, false);
            let arg = PossessionArg { from_id: iid, to_id: iid, result: pos as i32, ..Default::default() };
            broadcast(w, EventType::Possession, Some(&MapEventArgs::Possession(arg)), i, true);
            continue;
        }
        let (x, y, dir) = xy_dir(w, i);
        reset(w, i);
        clear_item(w, host, pos);
        save_pc(w, i);
        if online {
            let arg = PossessionArg { from_id: iid, to_id: 0, result: pos as i32, cancel: true, x, y, dir, ..Default::default() };
            broadcast(w, EventType::Possession, Some(&MapEventArgs::Possession(arg)), i, true);
            pc_calc(w, i, true);
        } else {
            crate::world::actors::drop_actor(w, i);
        }
    }
}

/// Handles the possession cancel (0x177F).
pub fn on_possession_cancel(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let pos = pos_of(p.get_u8_at(2)?);
    let me = w.session_pc(sid)?;
    cancel(w, me, pos);
    Ok(())
}

fn clear_item(w: &mut World, pc: ActorKey, pos: Pos) {
    if let Some(it) = equip_slot(pos).and_then(|s| w.pc_mut(pc).ok()?.inventory.equipment_mut(s)) {
        it.possessioned_actor = None;
        it.possession_owner = None;
    }
}

fn reset(w: &mut World, pc: ActorKey) {
    if let Ok(p) = w.pc_mut(pc) {
        p.possession_target = 0;
        p.possession_position = Pos::None;
    }
}

/// `Pos::None` ends my own possession; another position kicks the possessor of my item there.
pub(crate) fn cancel(w: &mut World, me: ActorKey, pos: Pos) {
    let Ok(m) = w.pc(me) else { return };
    let (my_id, my_char, map) = (m.actor_id, m.char_id, m.map_id);
    if pos == Pos::None {
        let (target, my_pos) = (m.possession_target, m.possession_position);
        let Some(host) = w
            .maps
            .get(&map)
            .and_then(|mp| mp.actors_by_id.get(&lumeris_db::ids::ActorId(target)))
            .copied()
        else {
            return;
        };
        let (x, y, dir) = xy_dir(w, me);
        let mut arg = PossessionArg {
            from_id: my_id.0,
            to_id: 0,
            result: my_pos as i32,
            comment: String::new(),
            cancel: true,
            x,
            y,
            dir,
        };
        if matches!(w.resolve(host).map(|a| &a.actor), Some(Actor::Item(_))) {
            clear_item(w, me, my_pos);
            reset(w, me);
            arg.to_id = 0xFFFF_FFFF;
            crate::world::actors::drop_actor(w, host);
        } else if w.pc(host).is_ok() {
            arg.to_id = host.id.0;
            let borrowed = equip_slot(my_pos)
                .and_then(|s| w.pc(host).ok()?.inventory.equipment(s))
                .map(|i| (i.slot, i.possession_owner));
            if let Some((slot, owner)) = borrowed
                && owner == Some(my_char)
            {
                clear_item(w, me, my_pos);
                // the borrowed item is deleted straight from its equip slot (no move to the bag first); the delete
                // sends the item delete packet
                crate::item::delete_item(w, host, slot, 1, false);
                broadcast(w, EventType::ChangeEquip, None, host, true);
            }
            clear_item(w, host, my_pos);
            reset(w, me);
            pc_calc(w, me, true);
            pc_calc(w, host, true);
        } else {
            return;
        }
        broadcast(
            w,
            EventType::Possession,
            Some(&MapEventArgs::Possession(arg)),
            me,
            true,
        );
        return;
    }
    let Some(possessor_char) =
        equip_slot(pos).and_then(|s| w.pc(me).ok()?.inventory.equipment(s)?.possessioned_actor)
    else {
        return;
    };
    let Some(&possessor) = w.pc_by_char.get(&possessor_char) else {
        clear_item(w, me, pos);
        return;
    };
    let Ok(pp) = w.pc(possessor) else { return };
    let (pid, ppos, ptarget, online) = (
        pp.actor_id.0,
        pp.possession_position,
        pp.possession_target,
        pp.online,
    );
    let (x, y, dir) = xy_dir(w, me);
    let mut arg = PossessionArg {
        from_id: pid,
        to_id: my_id.0,
        result: ppos as i32,
        comment: String::new(),
        cancel: true,
        x,
        y,
        dir,
    };
    let owner =
        equip_slot(pos).and_then(|s| w.pc(me).ok()?.inventory.equipment(s)?.possession_owner);
    if owner.is_some_and(|o| o != my_char) {
        clear_item(w, possessor, ppos);
        if let Some(slot) = equip_slot(pos)
            .and_then(|s| w.pc(me).ok()?.inventory.equipment(s))
            .map(|i| i.slot)
        {
            crate::item::delete_item(w, me, slot, 1, false);
        }
        broadcast(w, EventType::ChangeEquip, None, me, true);
        broadcast(
            w,
            EventType::Possession,
            Some(&MapEventArgs::Possession(arg)),
            me,
            true,
        );
        // a disconnected possessor falls back to the ground as an item actor instead of losing its possession
        if !online {
            redrop(w, possessor, ppos);
            pc_calc(w, me, true);
            return;
        }
    } else {
        let actor2 = w
            .maps
            .get(&map)
            .and_then(|mp| mp.actors_by_id.get(&lumeris_db::ids::ActorId(ptarget)))
            .copied();
        if let Some(a2) = actor2 {
            if matches!(w.resolve(a2).map(|a| &a.actor), Some(Actor::Item(_))) {
                crate::world::actors::drop_actor(w, a2);
            }
            if !online {
                arg.from_id = 0xFFFF_FFFF;
            }
        }
        broadcast(
            w,
            EventType::Possession,
            Some(&MapEventArgs::Possession(arg)),
            me,
            true,
        );
    }
    reset(w, possessor);
    clear_item(w, me, pos);
    pc_calc(w, me, true);
}

/// Possession cancel at a position (item hook).
pub fn cancel_possession(w: &mut World, pc: ActorKey, pos: Pos) {
    cancel(w, pc, pos);
}

/// Possession READY cancelled from elsewhere (damage, equip, map change). The map-change caller passes
/// `send_buff_change = false`; the flag is cleared either way.
pub fn possession_prepare_cancel(w: &mut World, pc: ActorKey, send_buff_change: bool) {
    w.remove_task(pc, "Possession");
    let ready = w
        .resolve(pc)
        .is_some_and(|a| a.actor.buff.test(BuffFlag::GetReadyPossession));
    if ready {
        if let Some(a) = w.resolve_mut(pc) {
            a.actor.buff.set(BuffFlag::GetReadyPossession, false);
        }
        if send_buff_change {
            broadcast(w, EventType::BuffChange, None, pc, true);
        }
    }
}

/// Handles the possession catalog request (0x178E).
pub fn on_possession_catalog_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let pos = p.get_u8_at(2)?;
    let page = p.get_u16_at(3)?;
    let me = w.session_pc(sid)?;
    let map = w.pc(me)?.map_id;
    let list: Vec<ActorKey> = w
        .maps
        .get(&map)
        .map(|m| m.actors_by_id.values().copied().collect())
        .unwrap_or_default();
    // a plain dropped item (no possessor) is skipped
    let mut rows = Vec::new();
    for k in list {
        let Some(Actor::Item(ai)) = w.resolve(k).map(|a| &a.actor) else {
            continue;
        };
        let Some(c) = ai.item.possessioned_actor else {
            continue;
        };
        let Some(pp) = w.pc_by_char.get(&c).and_then(|&o| w.pc(o).ok()) else {
            continue;
        };
        if pp.possession_position as u8 == pos {
            rows.push((k.id.0, ai.comment.clone(), ai.item.clone()));
        }
    }
    let skip = 5 * (i32::from(page) - 1).max(0) as usize;
    for (i, (id, comment, item)) in rows.into_iter().skip(skip).take(5).enumerate() {
        w.send(
            sid,
            pk::possession_catalog(id, &comment, i as u32 + 1, &item),
        );
    }
    w.send(sid, pk::catalog_end(page));
    Ok(())
}

/// Handles the possession catalog item info request (0x1791).
pub fn on_possession_catalog_item_info_request(
    w: &mut World,
    sid: SessionId,
    p: &mut Packet,
) -> HResult {
    let id = p.get_u32_at(2)?;
    let me = w.session_pc(sid)?;
    let map = w.pc(me)?.map_id;
    let Some(k) = w
        .maps
        .get(&map)
        .and_then(|m| m.actors_by_id.get(&lumeris_db::ids::ActorId(id)))
        .copied()
    else {
        return Ok(());
    };
    let Some(Actor::Item(ai)) = w.resolve(k).map(|a| &a.actor) else {
        return Ok(());
    };
    let lv = ai.item.base_data(items()).possible_lv;
    let (item_id, (x, y, _)) = (ai.item.id, xy_dir(w, k));
    w.send(sid, pk::catalog_item_info(id, item_id, lv, x, y));
    Ok(())
}

fn partner_slot_field(p: &mut lumeris_db::actor::ActorPc, pos: Pos) -> Option<&mut u32> {
    Some(match pos {
        Pos::RightHand => &mut p.possession_partner_slot_id_in_right_hand,
        Pos::LeftHand => &mut p.possession_partner_slot_id_in_left_hand,
        Pos::Neck => &mut p.possession_partner_slot_id_in_accesory,
        Pos::Chest => &mut p.possession_partner_slot_id_in_clothes,
        Pos::None => return None,
    })
}

/// Handles the partner possession request (0x17A2).
pub fn on_partner_possession_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(2)?;
    let raw = p.get_u8_at(6)?;
    let me = w.session_pc(sid)?;
    let Some(item) = w.pc(me)?.inventory.get_item(slot) else {
        return Ok(());
    };
    if item.base_data(items()).item_type != ItemType::PARTNER {
        return Ok(());
    }
    let pict = item.base_data(items()).pet_id;
    let possessors = possessed_actors(w, me);
    let m = w.pc(me)?;
    if !possessors.is_empty() || m.possession_target != 0 {
        w.send(sid, pk::possession_partner_result(slot, 0xFF, 0));
        return Ok(());
    }
    let pos = pos_of(raw);
    // security: a partner item may hold only one position, so its bonus cannot stack across several
    if m.possession_partner_item_slot
        .iter()
        .any(|(&k, &v)| v == slot && k != pos)
    {
        w.send(sid, pk::possession_partner_result(slot, 0xFF, 0));
        return Ok(());
    }
    if !partner_capacity_ok(
        m.possession_partner_item_slot.keys().copied(),
        pos,
        possessors.iter().filter(|&&k| k != me).count(),
    ) {
        w.send(sid, pk::possession_partner_result(slot, 0xF8, 0));
        return Ok(());
    }
    let occupied = equip_slot(pos).is_some_and(|s| m.inventory.equipment(s).is_some());
    let pm = w.pc_mut(me)?;
    if let Some(f) = partner_slot_field(pm, pos) {
        *f = if occupied { pict } else { 0 };
    }
    if occupied {
        pm.possession_partner_item_slot.insert(pos, slot);
    } else {
        pm.possession_partner_item_slot.remove(&pos);
    }
    recalc_possession_bonus(w, me);
    crate::status_calc::calc_status(w, me);
    w.send(sid, pk::possession_partner_result(slot, raw, pict));
    crate::pc::info::send_player_info(w, sid);
    broadcast(w, EventType::CharInfoUpdate, None, me, true);
    Ok(())
}

/// `|partner slots other than pos| + |other possessors| < 3`.
pub fn partner_capacity_ok(keys: impl Iterator<Item = Pos>, pos: Pos, possessors: usize) -> bool {
    keys.filter(|&k| k != pos).count() + possessors < 3
}

/// Handles the partner possession cancel (0x17A4).
pub fn on_partner_possession_cancel(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let raw = p.get_u8_at(2)?;
    let me = w.session_pc(sid)?;
    cancel_partner(w, me, raw);
    Ok(())
}

/// Ends the partner possession at position `raw` (also the unequip click on a partner-possessed item).
pub fn cancel_partner(w: &mut World, me: ActorKey, raw: u8) {
    let pos = pos_of(raw);
    let Ok(pm) = w.pc_mut(me) else { return };
    if let Some(f) = partner_slot_field(pm, pos) {
        *f = 0;
    }
    pm.possession_partner_item_slot.remove(&pos);
    recalc_possession_bonus(w, me);
    crate::status_calc::calc_status(w, me);
    if let Some(sid) = w.session_of(me) {
        w.send(sid, pk::possession_partner_cancel(raw));
        crate::pc::info::send_player_info(w, sid);
    }
    broadcast(w, EventType::CharInfoUpdate, None, me, true);
}

/// security: a possessed partner item that left the inventory (trade, sale, drop, warehouse) loses its position, so
/// one item cannot buff every character it passes through.
pub fn drop_stale(w: &mut World, pc: ActorKey) {
    let Ok(p) = w.pc_mut(pc) else { return };
    let stale: Vec<Pos> = p
        .possession_partner_item_slot
        .iter()
        .filter(|(_, s)| p.inventory.get_item(**s).is_none_or(|i| i.base_data(items()).item_type != ItemType::PARTNER))
        .map(|(&k, _)| k)
        .collect();
    if stale.is_empty() {
        return;
    }
    for pos in stale {
        if let Some(f) = partner_slot_field(p, pos) {
            *f = 0;
        }
        p.possession_partner_item_slot.remove(&pos);
    }
    refresh_bonus(w, pc);
}

/// Recalculates the possession bonus and the status, then tells the client and the viewers.
fn refresh_bonus(w: &mut World, pc: ActorKey) {
    recalc_possession_bonus(w, pc);
    crate::status_calc::calc_status(w, pc);
    if let Some(sid) = w.session_of(pc) {
        crate::pc::info::send_player_info(w, sid);
    }
    broadcast(w, EventType::CharInfoUpdate, None, pc, true);
}

const PY_ATK: [f32; 4] = [0.035, 0.019, 0.020, 0.012];

/// Recalculates the partner possession bonus.
pub fn recalc_possession_bonus(w: &mut World, pc: ActorKey) {
    let Ok(p) = w.pc(pc) else { return };
    let lv = i32::from(p.level());
    let slots: Vec<(Pos, u32)> = p
        .possession_partner_item_slot
        .iter()
        .map(|(&k, &v)| (k, v))
        .collect();
    let mut bonus = [0i16; 17];
    let mut stale = Vec::new();
    for (pos, slot) in slots {
        let Some(item) = w
            .pc(pc)
            .ok()
            .and_then(|p| p.inventory.get_item(slot))
            .cloned()
        else {
            stale.push(pos);
            continue;
        };
        if item.base_data(items()).item_type != ItemType::PARTNER {
            stale.push(pos);
            continue;
        }
        let Some(src) = stat_source(w, pc, &item) else {
            continue;
        };
        let idx = pos as usize;
        if idx > 3 {
            continue;
        }
        let m = super::status::level_diff_multiplier(i32::from(src.level()) - lv);
        let s = &src.status;
        let cap = |v: f32, py: [f32; 4], cap: [i32; 4]| {
            super::status::apply_cap(v * py[idx] * m, cap[idx])
        };
        let free = |v: f32, py: [f32; 4]| super::status::apply_cap(v * py[idx] * m, -1);
        let atk_cap = [100, 50, 55, 35];
        let vals = [
            cap(f32::from(s.max_atk1), PY_ATK, atk_cap),
            cap(f32::from(s.min_atk1), PY_ATK, atk_cap),
            cap(f32::from(s.max_atk2), PY_ATK, atk_cap),
            cap(f32::from(s.min_atk2), PY_ATK, atk_cap),
            cap(f32::from(s.max_atk3), PY_ATK, atk_cap),
            cap(f32::from(s.min_atk3), PY_ATK, atk_cap),
            cap(f32::from(s.max_matk), PY_ATK, [80, 40, 45, 30]),
            cap(f32::from(s.min_matk), PY_ATK, [80, 40, 45, 30]),
            cap(
                f32::from(s.def_add),
                [0.045, 0.140, 0.080, 0.075],
                [2, 7, 4, 3],
            ),
            cap(
                f32::from(s.mdef_add),
                [0.035, 0.140, 0.090, 0.075],
                [2, 7, 4, 3],
            ),
            cap(
                f32::from(s.hit_melee),
                [0.035, 0.015, 0.022, 0.012],
                [28, 12, 18, 9],
            ),
            cap(
                f32::from(s.hit_ranged),
                [0.035, 0.015, 0.022, 0.012],
                [31, 13, 19, 10],
            ),
            free(f32::from(s.avoid_melee), [0.016, 0.012, 0.035, 0.021]),
            free(f32::from(s.avoid_ranged), [0.016, 0.035, 0.018, 0.016]),
            cap(
                src.max_hp as f32,
                [0.006, 0.009, 0.009, 0.017],
                [300, 450, 450, 850],
            ),
            free(src.max_mp as f32, [0.012, 0.019, 0.019, 0.035]),
            free(src.max_sp as f32, [0.012, 0.019, 0.019, 0.035]),
        ];
        for (b, v) in bonus.iter_mut().zip(vals) {
            *b = b.wrapping_add(v);
        }
    }
    let Ok(p) = w.pc_mut(pc) else { return };
    for k in stale {
        p.possession_partner_item_slot.remove(&k);
    }
    let s = &mut p.status;
    [
        s.max_atk1_petpy,
        s.min_atk1_petpy,
        s.max_atk2_petpy,
        s.min_atk2_petpy,
        s.max_atk3_petpy,
        s.min_atk3_petpy,
        s.max_matk_petpy,
        s.min_matk_petpy,
        s.def_add_petpy,
        s.mdef_add_petpy,
        s.hit_melee_petpy,
        s.hit_ranged_petpy,
        s.avoid_melee_petpy,
        s.avoid_ranged_petpy,
        s.hp_petpy,
        s.mp_petpy,
        s.sp_petpy,
    ] = bonus;
    // intentional: reset, never accumulated
    (s.aspd_petpy, s.cspd_petpy) = (0, 0);
}

/// The partner whose stats a possession bonus reads: the summoned partner if it is this item's, else a detached copy
/// from the store, calculated without an event sink. A record not in the store (or a never-summoned item, apid 0)
/// contributes nothing this time; it is loaded (or created) off the lock and the bonus is recalculated then.
fn stat_source(
    w: &mut World,
    pc: ActorKey,
    item: &lumeris_db::item::Item,
) -> Option<lumeris_db::actor::ActorPartner> {
    if let Some(p) = super::summoned(w, pc).and_then(|k| super::partner_ref(w, k))
        && p.actor_partner_id == item.actor_partner_id
        && item.actor_partner_id != 0
    {
        return Some(p.clone());
    }
    let rec = w
        .partner
        .store
        .get(&item.actor_partner_id)
        .filter(|_| item.actor_partner_id != 0)
        .cloned();
    let Some(rec) = rec else {
        prefetch(w, pc, item);
        return None;
    };
    let mut a = lumeris_db::actor::ActorPartner::from_record(
        &lumeris_db::data::gd().partners,
        items(),
        item,
        rec,
    )?;
    a.owner = Some(pc);
    let owner = super::owner_info(w, Some(pc));
    super::status::calc_partner_status(&mut a, owner, items());
    Some(a)
}

/// Loads `item`'s partner record into the store off the lock (after pending saves); a never-summoned item (apid 0)
/// gets a fresh record first, as its first summon would. When the item still holds a possession position of `pc`,
/// the bonus is recalculated with it.
pub(crate) fn prefetch(w: &mut World, pc: ActorKey, item: &lumeris_db::item::Item) {
    let apid = item.actor_partner_id;
    if apid != 0 && w.partner.store.contains_key(&apid) {
        return;
    }
    let data = if apid == 0 {
        let Some(d) = lumeris_db::data::gd().partners.get_partner_data(item.base_data(items()).pet_id).cloned() else {
            return;
        };
        Some(d)
    } else {
        None
    };
    let (slot, item_id) = (item.slot, item.id);
    let dbq = w.db.clone();
    w.spawn.db_then(
        move |db| {
            Box::pin(async move {
                dbq.barrier().await;
                let apid = match &data {
                    // Limit: two recalcs before this completes create two rows (one stays unused); a pending set
                    // would avoid it if it ever matters
                    Some(d) => db.create_partner(&lumeris_db::persist::PartnerRow::new_for_item(d)).await.ok()?,
                    None => apid,
                };
                Some((apid, db.get_partner(apid).await.ok()??))
            })
        },
        move |w: &mut World, r: Option<(u32, lumeris_db::persist::PartnerRecord)>| {
            if let Some((apid, rec)) = r {
                partner_loaded(w, pc, slot, item_id, apid, rec);
            }
        },
    );
}

/// Completion of [`prefetch`]: a new record goes to the item at `slot` only if it is still the same never-summoned
/// item; the record joins the store, and the bonus is recalculated when a possession position still holds it.
pub fn partner_loaded(
    w: &mut World,
    pc: ActorKey,
    slot: u32,
    item_id: u32,
    apid: u32,
    rec: lumeris_db::persist::PartnerRecord,
) {
    let Ok(p) = w.pc_mut(pc) else { return };
    if let Some(it) = p.inventory.get_item_mut(slot)
        && it.id == item_id
        && it.actor_partner_id == 0
    {
        it.actor_partner_id = apid;
    }
    let held = p
        .possession_partner_item_slot
        .values()
        .any(|&s| p.inventory.get_item(s).is_some_and(|i| i.actor_partner_id == apid));
    w.partner.store.entry(apid).or_insert(rec);
    if held {
        refresh_bonus(w, pc);
    }
}

/// The possessors of `d` that are hit instead of it: online ones that fail their cancel roll and pass the position
/// roll.
pub fn process_attack_possession(w: &mut World, d: ActorKey) -> Vec<ActorKey> {
    if w.pc(d).is_err() {
        return Vec::new();
    }
    let shield = w
        .pc(d)
        .ok()
        .and_then(|p| p.inventory.equipment(EquipSlot::LeftHand))
        .is_some_and(|i| i.base_data(items()).item_type == ItemType::SHIELD);
    let mut out = Vec::new();
    for i in possessed_actors(w, d) {
        let Ok(p) = w.pc(i) else { continue };
        if !p.online {
            continue;
        }
        let (cancel, pos) = (i32::from(p.status.possession_cancel), p.possession_position);
        if w.rnd(0, 99) < cancel {
            continue;
        }
        let lim = match pos {
            Pos::Neck => 8,
            Pos::Chest => 12,
            Pos::RightHand => 15,
            Pos::LeftHand if shield => 18,
            Pos::LeftHand => 13,
            Pos::None => continue,
        };
        if w.rnd(0, 99) < lim {
            out.push(i);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partner_capacity() {
        let keys = [Pos::RightHand, Pos::LeftHand];
        assert!(partner_capacity_ok(keys.into_iter(), Pos::RightHand, 1));
        assert!(!partner_capacity_ok(keys.into_iter(), Pos::Neck, 1));
        assert_eq!(pk::possession_partner_result(5, 0xF8, 0)[6], 0xF8);
    }
}
