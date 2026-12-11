//! Partner handlers: perks, AI setup, equipment, food, cubes, summon, transfer and rebirth.

use lumeris_db::actor::{Actor, ActorPartner};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{EquipSlot, ItemType, SearchType};
use lumeris_db::partner::PartnerCubeType;
use lumeris_db::persist::PartnerRecord;
use lumeris_lib::Packet;

use super::{
    Ctx, basic_detail, calc, fmt, gpet, gpet_sid, items, now, partner_mut, partner_ref, pc_calc,
    save, sys, sys_pc, with_partner_ai,
};
use crate::HResult;
use crate::ids::SessionId;
use crate::packets::partner as pk;
use crate::partner::tasks;
use crate::world::{HandlerKind, World};

const FOOD_MAX: usize = 20;

fn perks(p: &ActorPartner) -> [u8; 6] {
    [p.perk0, p.perk1, p.perk2, p.perk3, p.perk4, p.perk5]
}

fn set_perks(p: &mut ActorPartner, v: [u8; 6]) {
    [p.perk0, p.perk1, p.perk2, p.perk3, p.perk4, p.perk5] = v;
}

/// Handles the perk preview (0x217C).
pub fn on_partner_perk_preview(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let mut v = [0u8; 6];
    for (i, x) in v.iter_mut().enumerate() {
        *x = p.get_u8_at(7 + i)?;
    }
    let Some(c) = gpet_sid(w, sid) else {
        return Ok(());
    };
    let Some(a) = partner_mut(w, c.partner) else {
        return Ok(());
    };
    let old = perks(a);
    set_perks(a, v);
    calc(w, c.partner);
    let Some(b) = partner_ref(w, c.partner).map(pk::perk_preview) else {
        return Ok(());
    };
    if let Some(a) = partner_mut(w, c.partner) {
        set_perks(a, old);
    }
    calc(w, c.partner);
    w.send(sid, b);
    Ok(())
}

/// Handles the perk confirm (0x217E).
pub fn on_partner_perk_confirm(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let mut req = [0u8; 6];
    for (i, x) in req.iter_mut().enumerate() {
        *x = p.get_u8_at(8 + i)?;
    }
    let Some(c) = gpet_sid(w, sid) else {
        return Ok(());
    };
    let Some(a) = partner_mut(w, c.partner) else {
        return Ok(());
    };
    let mut v = perks(a);
    let before = a.perk_point;
    confirm_perks(&mut a.perk_point, &mut v, req);
    // security: a save is queued only when points were spent, so a flood of empty confirms queues nothing
    let spent = a.perk_point != before;
    set_perks(a, v);
    calc(w, c.partner);
    if let Some(b) = partner_ref(w, c.partner).map(|a| pk::perk_confirm(c.slot, a)) {
        w.send(sid, b);
    }
    if spent {
        save(w, c.partner);
    }
    basic_detail(w, sid);
    pc_calc(w, c.pc, false);
    Ok(())
}

/// Each requested point costs one perk point while the perk is below 100.
pub fn confirm_perks(point: &mut u16, v: &mut [u8; 6], req: [u8; 6]) {
    for k in 0..6 {
        for _ in 0..req[k] {
            if *point >= 1 && v[k] < 100 {
                *point -= 1;
                v[k] += 1;
            }
        }
    }
}

/// Handles the AI mode selection (0x2180).
pub fn on_partner_ai_mode_selection(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let mode = p.get_u8_at(6)?;
    let Some(c) = gpet_sid(w, sid) else {
        return Ok(());
    };
    if mode > 9 {
        return Ok(());
    }
    let mut changed = false;
    if let Some(a) = partner_mut(w, c.partner) {
        changed = a.ai_mode != mode;
        a.ai_mode = mode;
        a.last_master_action_time = now();
    }
    if mode == 2 {
        w.pc_mut(c.pc)?.partner_target = None;
        with_partner_ai(w, c.partner, |ai, w| ai.stop_attacking(w));
    }
    // security: an unchanged mode is not saved again (one save per packet would flood the DB queue)
    if changed {
        save(w, c.partner);
    }
    w.send(sid, pk::ai_mode_selection(c.slot, mode));
    Ok(())
}

/// Handles the AI detail window open (0x2182).
pub fn on_partner_ai_open(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    ai_open(w, sid);
    Ok(())
}

/// Sends the AI detail sheets to the owner (also after slot release, AI2 unlock, cube learn/delete).
pub(crate) fn ai_open(w: &mut World, sid: SessionId) {
    let Some(c) = gpet_sid(w, sid) else { return };
    let Some(a) = partner_ref(w, c.partner) else {
        return;
    };
    let sheets = [
        pk::AiSheet {
            conditions: &a.ai_conditions,
            reactions: &a.ai_reactions,
            intervals: &a.ai_intervals,
            states: &a.ai_states,
            basic: a.basic_ai_mode,
        },
        pk::AiSheet {
            conditions: &a.ai_conditions_2,
            reactions: &a.ai_reactions_2,
            intervals: &a.ai_intervals_2,
            states: &a.ai_states_2,
            basic: a.basic_ai_mode_2,
        },
    ];
    let cubes = [
        a.equipcubes_condition.as_slice(),
        a.equipcubes_action.as_slice(),
        a.equipcubes_activeskill.as_slice(),
        a.equipcubes_passiveskill.as_slice(),
    ];
    let b = pk::ai_detail(c.slot, sheets, cubes, |id| {
        gd().partners
            .cubes
            .get_cube_unique_id(id)
            .map(|q| (q.parameter1, q.parameter2))
    });
    w.send(sid, b);
}

/// Handles the AI detail setup (0x2184).
pub fn on_partner_ai_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let s = pk::parse_ai_setup(p);
    let Some(c) = gpet_sid(w, sid) else {
        return Ok(());
    };
    let Some(a) = partner_ref(w, c.partner) else {
        return Ok(());
    };
    let (rank, rel) = (a.rank, a.reliability);
    // security: only cubes the partner learned are accepted, not any cube id within rank and reliability
    let learned = |id: &u16, react: bool| {
        if react {
            a.equipcubes_action.contains(id) || a.equipcubes_activeskill.contains(id)
        } else {
            a.equipcubes_condition.contains(id)
        }
    };
    for (ids, what, react) in [(&s.conditions, "Condition", false), (&s.reactions, "Reaction", true)] {
        for &id in ids.iter().filter(|&&i| i != 0) {
            let Some(q) = gd().partners.cubes.get_cube_unique_id(id) else {
                continue;
            };
            if !learned(&id, react) {
                return Ok(());
            }
            if rank < q.partner_rank {
                let m = fmt(
                    &format!("{what} cube requires rank {{0}}, your partner is rank {{1}}."),
                    &[&q.partner_rank, &rank],
                );
                sys(w, sid, &m);
                return Ok(());
            }
            if rel < q.reliability {
                let m = fmt(
                    &format!("{what} cube requires reliability {{0}}, your partner has {{1}}."),
                    &[&q.reliability, &rel],
                );
                sys(w, sid, &m);
                return Ok(());
            }
        }
    }
    if s.page == 1 && !a.custom_ai2_unlocked {
        sys(w, sid, "Custom AI 2 is not unlocked for this partner.");
        return Ok(());
    }
    let rows = |v: &[u16; 10]| (0..10u8).zip(v.iter().copied()).collect();
    let states = (0..10u8).map(|i| (i, s.states & (1 << i) != 0)).collect();
    let Some(a) = partner_mut(w, c.partner) else {
        return Ok(());
    };
    if s.page == 1 {
        (a.ai_conditions_2, a.ai_reactions_2, a.ai_intervals_2) =
            (rows(&s.conditions), rows(&s.reactions), rows(&s.intervals));
        a.ai_states_2 = states;
        a.basic_ai_mode_2 = s.basic;
        a.ai_mode = 4;
    } else {
        (a.ai_conditions, a.ai_reactions, a.ai_intervals) =
            (rows(&s.conditions), rows(&s.reactions), rows(&s.intervals));
        a.ai_states = states;
        a.basic_ai_mode = s.basic;
        a.ai_mode = 3;
    }
    a.last_master_action_time = now();
    // repeated setups coalesce in the DB queue (`save_record`)
    save(w, c.partner);
    w.send(sid, pk::ai_setup_result(c.slot));
    Ok(())
}

/// Whether the partner equip cooldown is waived on the PC's map (healing maps, the owner's gardens, the tent map).
fn cooldown_exempt(w: &World, pc: ActorKey) -> bool {
    let Ok(p) = w.pc(pc) else { return false };
    let map = p.map_id;
    let garden = |g: Option<&lumeris_db::econ::garden::FGarden>| {
        g.is_some_and(|g| map == g.map_id || map == g.room_map_id)
    };
    crate::world::flags::map_has_flag(w, map, lumeris_db::map::MapFlags::HEALING.0 as u32)
        || garden(p.fgarden.as_ref())
        || garden(p.fgarden2.as_ref())
        || p.tent_actor
            .and_then(|t| w.resolve(t))
            .is_some_and(|t| t.actor.map_id == map)
}

/// Checks the partner equip requirements; the first failing check wins (negative result code).
pub fn check_equip_requirement(w: &mut World, pc: ActorKey, item: &lumeris_db::item::Item) -> i32 {
    let ty = item.base_data(items()).item_type;
    let ride = matches!(ty, ItemType::RIDE_PET | ItemType::RIDE_PARTNER);
    let Ok(p) = w.pc(pc) else { return 0 };
    let last = p.c_int["LastPartnerEquipTick"];
    if p.c_int.contains_key("LastPartnerEquipTick")
        && (0..30000).contains(&super::tick().wrapping_sub(last))
        && !ride
        && !cooldown_exempt(w, pc)
    {
        return -33;
    }
    use BuffFlag as B;
    if [
        B::Dead,
        B::Confused,
        B::Frozen,
        B::Paralysis,
        B::Sleep,
        B::Stone,
        B::Stun,
    ]
    .iter()
    .any(|&f| p.buff.test(f))
    {
        return -3;
    }
    let marionette = p.marionette.is_some();
    let partner = super::summoned(w, pc)
        .and_then(|k| partner_ref(w, k))
        .cloned();
    if let Some(a) = &partner {
        if a.mood == 0 {
            return -32;
        }
        if let Some(e) = gd().partners.get_partner_equip(item.id) {
            if e.partner_rank > 0 && a.rank < e.partner_rank {
                let m = fmt(
                    "パートナーランク{0}以上で装備できます。(現在: {1})",
                    &[&e.partner_rank, &a.rank],
                );
                super::sys_pc(w, pc, &m);
                return -15;
            }
            let sys_id = a.base_data.as_ref().map_or(0, |d| d.partner_system_id);
            if e.system_id != 0 && u16::from(e.system_id) != sys_id {
                super::sys_pc(
                    w,
                    pc,
                    "この装備は現在のパートナーの系統では装備できません。",
                );
                return -15;
            }
        }
    }
    if ride && marionette {
        return -2;
    }
    if item.base_data(items()).possible_rebirth && partner.is_some_and(|a| !a.rebirth) {
        return -31;
    }
    0
}

/// Handles equipping an item on the partner (0x218A).
pub fn on_partner_item_equip(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (slot, eq) = pk::parse_set_equip(p)?;
    let k = w.session_pc(sid)?;
    if crate::content::enshu::partner_locked(w, k, super::tick() as u32 as u64) {
        super::sys(w, sid, "You cannot re-equip your partner yet (Knight Drill 30s lock).");
        return Ok(());
    }
    let Some(c) = gpet_sid(w, sid) else {
        return Ok(());
    };
    if slot == 0xFFFF_FFFF {
        unequip(w, c, eq);
        return Ok(());
    }
    // security: a bag stack only (no worn, golem-warehouse or transformed item)
    let Some(item) = crate::housing::bag_item(w, c.pc, slot) else {
        return Ok(());
    };
    let r = check_equip_requirement(w, c.pc, &item);
    if r < 0 {
        let range = w.pc(c.pc)?.range;
        w.send(sid, pk::item_equip(0xFFFF_FFFF, 0xFF, r, range));
        return Ok(());
    }
    // an item without a partner equip slot is rejected before anything changes
    let Some(slot0) = item.base_data(items()).item_type.partner_equip_slot() else {
        return Ok(());
    };
    if let Some(occ) = partner_ref(w, c.partner).and_then(|a| a.equipments.get(&slot0)) {
        let s = if occ.base_data(items()).item_type == ItemType::UNION_WEAPON {
            0
        } else {
            1
        };
        unequip(w, c, s);
    }
    if item.stack == 0 {
        return Ok(());
    }
    // security: the partner gets the piece only if it really left the bag
    if crate::item::delete_item(w, c.pc, item.slot, 1, false) == 0 {
        return Ok(());
    }
    // the partner keeps its own one-piece copy, never the inventory item itself
    let mut one = item.clone();
    one.stack = 1;
    if let Some(a) = partner_mut(w, c.partner) {
        a.equipments.insert(slot0, one);
    }
    w.send(sid, pk::equip_result(c.slot, item.id, slot0, 0));
    save(w, c.partner);
    item_skills(w, c.partner, &item, true);
    calc(w, c.partner);
    basic_detail(w, sid);
    pc_calc(w, c.pc, true);
    Ok(())
}

/// Takes the partner's equipment in slot `eq` off and returns it to the owner.
fn unequip(w: &mut World, c: Ctx, eq: u8) {
    crate::content::enshu::lock_partner_reequip(w, c.pc, super::tick() as u32 as u64);
    let Some(ori) = partner_ref(w, c.partner)
        .and_then(|a| a.equipments.get(&eq))
        .cloned()
    else {
        return;
    };
    item_skills(w, c.partner, &ori, false);
    if let Some(s) = ori.base_data(items()).item_type.partner_equip_slot()
        && let Some(it) = partner_mut(w, c.partner).and_then(|a| a.equipments.remove(&s))
        && it.stack != 0
    {
        crate::item::add_item(w, c.pc, it, false, false);
    }
    save(w, c.partner);
    let Some(sid) = w.session_of(c.pc) else {
        return;
    };
    w.send(sid, pk::equip_result(c.slot, ori.id, eq, 1));
    calc(w, c.partner);
    basic_detail(w, sid);
    pc_calc(w, c.pc, true);
}

/// Adds or removes the skills an equipment piece gives the partner.
fn item_skills(w: &mut World, partner: ActorKey, item: &lumeris_db::item::Item, add: bool) {
    let b = item.base_data(items());
    let ids = [(u32::from(b.possible_skill), false), (u32::from(b.passive_skill), true)];
    for (id, passive_slot) in ids.into_iter().filter(|&(i, _)| i != 0) {
        let Some(a) = partner_mut(w, partner) else {
            return;
        };
        if !add {
            a.skills.remove(&id);
        } else if !a.skills.contains_key(&id)
            && let Some(s) = gd().skills.get_skill(id, 1)
        {
            a.skills.insert(id, s.clone());
            if passive_slot && !s.data.active {
                let mut arg = crate::events::SkillArg { skill: Some(s), ..Default::default() };
                (crate::hooks::hooks().skill.skill_cast)(w, partner, partner, &mut arg);
            }
        }
    }
}

/// Handles the partner food list edit (0x2199).
pub fn on_partner_food_list_set(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let mv = p.get_u8_at(2)?;
    let id = p.get_u32_at(3)?;
    let Some(c) = gpet_sid(w, sid) else {
        return Ok(());
    };
    let Some(a) = partner_ref(w, c.partner) else {
        return Ok(());
    };
    if mv == 1 {
        if a.foods.len() >= FOOD_MAX {
            sys(w, sid, "Partner auto-feed list is full (max 20)");
            return Ok(());
        }
        // an unknown item id is ignored
        if items().get(id).is_none() {
            return Ok(());
        }
    }
    let Some(a) = partner_mut(w, c.partner) else {
        return Ok(());
    };
    let slot = if mv == 1 {
        a.foods.push(items().new_item(id, true));
        a.foods.len() - 1
    } else {
        // an id not in the list is ignored
        let Some(i) = a.foods.iter().rposition(|f| f.id == id) else {
            return Ok(());
        };
        a.foods.remove(i);
        i
    };
    save(w, c.partner);
    w.send(sid, pk::food_list_result(slot as u8, mv, id));
    if mv == 1 {
        try_auto_feed(w, c.pc);
    }
    Ok(())
}

/// Feeds automatically when enabled, the food list is set, no feed runs and the feed time has come; also runs when a
/// feed ends.
pub(crate) fn try_auto_feed(w: &mut World, pc: ActorKey) {
    let Some(c) = gpet(w, pc) else { return };
    let Some(a) = partner_ref(w, c.partner) else {
        return;
    };
    let feeding = w
        .actor_rt(c.partner)
        .is_ok_and(|rt| rt.tasks.contains_key("Feed"));
    if !a.auto_feed_enabled || a.foods.is_empty() || feeding || a.next_feed_time > now() {
        return;
    }
    let ids: Vec<u32> = a.foods.iter().map(|f| f.id).collect();
    let Ok(p) = w.pc(pc) else { return };
    let slot = ids.iter().find_map(|&id| {
        let it = p.inventory.get_item_by(id, SearchType::ItemId)?;
        (it.stack >= 1 && gd().partners.get_partner_food(id).is_some()).then_some(it.slot)
    });
    if let Some(s) = slot {
        on_partner_feed(w, pc, s);
    }
}

/// Handles the auto-feed request (0x219B).
pub fn on_partner_auto_feed(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let food_slot = p.get_u32_at(6)?;
    let pc = w.session_pc(sid)?;
    let Some(partner) = super::summoned(w, pc) else {
        return Ok(());
    };
    let Some(id) = w.pc(pc)?.inventory.get_item(food_slot).map(|i| i.id) else {
        return Ok(());
    };
    if gd().partners.get_partner_food(id).is_none() {
        sys(w, sid, "This item cannot be fed to a partner.");
        return Ok(());
    }
    let Some(a) = partner_mut(w, partner) else {
        return Ok(());
    };
    if !a.foods.iter().any(|f| f.id == id) {
        if a.foods.len() >= FOOD_MAX {
            sys(w, sid, "Partner auto-feed list is full (max 20)");
            return Ok(());
        }
        a.foods.push(items().new_item(id, true));
    }
    set_auto_feed(w, pc, true);
    Ok(())
}

/// Turns auto-feed on or off (back off when the food list is empty).
pub fn set_auto_feed(w: &mut World, pc: ActorKey, on: bool) {
    let Some(partner) = super::summoned(w, pc) else {
        return;
    };
    let Some(a) = partner_mut(w, partner) else {
        return;
    };
    a.auto_feed_enabled = on;
    if on && a.foods.is_empty() {
        a.auto_feed_enabled = false;
        sys_pc(w, pc, "Auto-feed list is empty. Add snacks first.");
        return;
    }
    sys_pc(
        w,
        pc,
        if on {
            "Auto-feed enabled."
        } else {
            "Auto-feed disabled."
        },
    );
    if on {
        try_auto_feed(w, pc);
    }
}

/// Handles partner talk (0x21A0).
pub fn on_partner_talk(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let mut msg = p.get_string_at(12);
    // the chat text is capped at 255 encoded bytes
    while lumeris_lib::text::encode(&msg).len() > 255 {
        msg.pop();
    }
    let pc = w.session_pc(sid)?;
    if let Some(partner) = super::summoned(w, pc) {
        super::speak(w, partner, &msg);
    }
    Ok(())
}

/// Handles partner motion (0x21A1).
pub fn on_partner_motion(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = p.get_u32_at(2)?;
    let pc = w.session_pc(sid)?;
    let Some(pet) = w
        .pc(pc)?
        .inventory
        .equipment(EquipSlot::Pet)
        .map(|i| i.base_data(items()).id)
    else {
        return Ok(());
    };
    let Some(motions) = gd().partners.get_partner_motion(pet) else {
        return Ok(());
    };
    // the motion index and the summoned partner are checked before anything is sent
    let (Some(m), Some(partner)) = (motions.get(id as usize).cloned(), super::summoned(w, pc))
    else {
        return Ok(());
    };
    crate::social::chat::send_motion(
        w,
        sid,
        lumeris_db::global::MotionType(m.master_motion as u16),
        1,
    );
    let arg = crate::events::MapEventArgs::Chat(crate::events::ChatArg {
        content: String::new(),
        motion: lumeris_db::global::MotionType(m.partner_motion as u16),
        r#loop: 1,
        emotion: 0,
        expression: 0,
    });
    crate::world::broadcast::broadcast(
        w,
        crate::events::EventType::Motion,
        Some(&arg),
        partner,
        true,
    );
    if let Some(a) = partner_mut(w, partner) {
        a.motion = lumeris_db::global::MotionType(m.partner_motion as u16);
        a.motion_loop = true;
    }
    Ok(())
}

/// Handles partner food cooking (0x21A2).
pub fn on_partner_food_cook(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (fs, ms) = (p.get_u32_at(2)?, p.get_u32_at(6)?);
    let pc = w.session_pc(sid)?;
    // security: bag stacks only (no worn or golem-warehouse items)
    let (Some(food), Some(mat)) = (crate::housing::bag_item(w, pc, fs), crate::housing::bag_item(w, pc, ms)) else {
        sys(w, sid, "Invalid items for cooking.");
        return Ok(());
    };
    let Some(r) = gd()
        .partners
        .find_partner_food_recipe(food.id, mat.id)
        .cloned()
    else {
        let m = fmt(
            "No recipe found for {0} + {1}.",
            &[&food.base_data(items()).name, &mat.base_data(items()).name],
        );
        sys(w, sid, &m);
        return Ok(());
    };
    if items().get(r.output_id).is_none() {
        sys(w, sid, "Output item not found in item database.");
        return Ok(());
    }
    let mut out = items().new_item(r.output_id, true);
    out.stack = 1;
    let need = r.count.max(1);
    if food.stack < need {
        if r.count > 1 {
            sys(w, sid, &fmt("Not enough base food. Need {0}, have {1}.", &[&r.count, &food.stack]));
        } else {
            sys(w, sid, "Not enough base food.");
        }
        return Ok(());
    }
    // security: one material is always taken, and one stack used as both food and material must cover both
    if mat.stack < 1 || (fs == ms && food.stack < need + 1) {
        sys(w, sid, "Not enough material.");
        return Ok(());
    }
    crate::item::delete_item(w, pc, fs, need, false);
    crate::item::delete_item(w, pc, ms, 1, false);
    let name = out.base_data(items()).name.clone();
    crate::item::add_item(w, pc, out, false, false);
    sys(w, sid, &fmt("Cooked {0}!", &[&name]));
    w.send(sid, pk::cook_result(r.output_id, fs, ms));
    Ok(())
}

/// Handles partner cube delete (0x2188).
pub fn on_partner_cube_delete(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = p.get_u16_at(6)?;
    // the PET item and a live partner are required (`gpet_sid`)
    let Some(c) = gpet_sid(w, sid) else {
        return Ok(());
    };
    let Some(a) = partner_mut(w, c.partner) else {
        return Ok(());
    };
    let mut removed = false;
    for l in [
        &mut a.equipcubes_activeskill,
        &mut a.equipcubes_passiveskill,
        &mut a.equipcubes_action,
        &mut a.equipcubes_condition,
    ] {
        let n = l.len();
        l.retain(|&x| x != id);
        removed |= l.len() != n;
    }
    set_partner_skills(w, c.partner);
    apply_passive_cubes(w, c.partner);
    ai_open(w, sid);
    // security: a cube the partner does not have saves nothing (one save per packet would flood the DB queue)
    if removed {
        save(w, c.partner);
    }
    Ok(())
}

/// Applies the partner's passive cubes; killer cubes are 7203-7213.
pub(crate) fn apply_passive_cubes(w: &mut World, partner: ActorKey) {
    use lumeris_db::global::Race;
    const KILLER: [Race; 11] = [
        Race::HUMAN,
        Race::BIRD,
        Race::ANIMAL,
        Race::PLANT,
        Race::ROCK,
        Race::INSECT,
        Race::WATER_ANIMAL,
        Race::ELEMENT,
        Race::MAGIC_CREATURE,
        Race::MACHINE,
        Race::UNDEAD,
    ];
    use crate::combat::additions::{self, Buff, Class};
    let passives: Vec<String> = w.resolve(partner).map_or_else(Vec::new, |x| {
        let adds = &x.actor.status.additions;
        adds.keys()
            .filter(|n| adds.get(n).and_then(|b| b.as_any().downcast_ref::<Buff>()).is_some_and(|b| b.class == Class::Passive))
            .map(str::to_owned)
            .collect()
    });
    for n in passives {
        additions::remove(w, partner, &n);
    }
    let owner = partner_ref(w, partner).and_then(|p| super::owner_info(w, p.owner));
    let Some(a) = partner_mut(w, partner) else {
        return;
    };
    a.killer_bonus.clear();
    let mut sums = [0i32; 5];
    let mut procs = Vec::new();
    for &id in &a.equipcubes_passiveskill {
        let Some(q) = gd().partners.cubes.get_cube_unique_id(id) else {
            continue;
        };
        match q.skill_id {
            7200 => sums[0] += q.parameter1,
            7201 => sums[1] += q.parameter1,
            7202 => sums[2] += q.parameter1,
            // killer cubes: only a positive bonus counts, the strongest per race (cubes of one race do not stack)
            k @ 7203..=7213 if q.parameter2 > 0 => {
                let race = KILLER[(k - 7203) as usize].0;
                let v = a.killer_bonus.entry(race).or_insert(q.parameter2);
                *v = (*v).max(q.parameter2);
            }
            7222 => sums[3] += q.parameter2,
            7223 => sums[4] += q.parameter2,
            // a killer cube with a bonus <= 0 adds nothing and is not run as a passive skill either
            7203..=7213 => {}
            sk => procs.push(sk),
        }
    }
    for (k, v) in [
        "PassiveHpRec",
        "PassiveMpRec",
        "PassiveSpRec",
        "PassiveDefPct",
        "PassiveMdefPct",
    ]
    .iter()
    .zip(sums)
    {
        a.base.t_int.0.insert((*k).into(), v);
    }
    // the passive skills run after the stash; no passive handler reads these keys or `killer_bonus`
    for id in procs {
        let Some(s) = gd().skills.get_skill(id, 1).filter(|s| !s.data.active) else { continue };
        if !(crate::hooks::hooks().skill.has_handler)(id) {
            continue;
        }
        let lv = s.level;
        let mut arg = crate::events::SkillArg { skill: Some(s), ..Default::default() };
        (crate::hooks::hooks().skill.proc_skill)(w, id, partner, Some(partner), &mut arg, lv);
    }
    let Some(a) = partner_mut(w, partner) else {
        return;
    };
    super::status::refresh_mp_sp_recovery(a, owner);
}

/// Feeds the partner from inventory `slot`; true if fed.
pub fn on_partner_feed(w: &mut World, pc: ActorKey, slot: u32) -> bool {
    let Some(sid) = w.session_of(pc) else {
        return false;
    };
    if w.session(sid)
        .is_ok_and(|s| s.script.current_event.is_some())
    {
        return false;
    }
    let Some(c) = gpet(w, pc) else { return false };
    let Some(id) = w
        .pc(pc)
        .ok()
        .and_then(|p| p.inventory.get_item(slot))
        .map(|i| i.id)
    else {
        return false;
    };
    let Some(food) = gd().partners.get_partner_food(id).cloned() else {
        sys(w, sid, "This item cannot be fed to a partner.");
        return false;
    };
    let Some(a) = partner_ref(w, c.partner) else {
        return false;
    };
    let wait = (a.next_feed_time - now()).as_seconds_f64();
    if wait > 0.0 {
        sys(
            w,
            sid,
            &format!("Partner cannot eat yet. Wait {} seconds.", wait as i32),
        );
        return false;
    }
    if w.actor_rt(c.partner)
        .is_ok_and(|rt| rt.tasks.contains_key("Feed"))
    {
        sys(w, sid, "Partner is already full");
        return false;
    }
    let (rank, name) = (a.rank, a.name.clone());
    let rank_exp = if rank >= 110 { 0 } else { food.rank_exp };
    crate::combat::exp::apply_partner_food_exp(w, pc, u64::from(rank_exp));
    if rank_exp > 0 {
        sys(
            w,
            sid,
            &format!("Partner {name} gained {rank_exp} rank EXP"),
        );
    }
    if let Some(a) = partner_mut(w, c.partner) {
        a.reliability_up_rate = food.reliability_up_rate;
        a.next_feed_time = now() + chrono::TimeDelta::seconds(i64::from(food.next_feed_time));
    }
    tasks::start_feed(
        w,
        c.partner,
        food.next_feed_time
            .saturating_mul(1000)
            .min(i32::MAX as u32) as i32,
    );
    crate::item::delete_item(w, pc, slot, 1, false);
    let Some(a) = partner_ref(w, c.partner) else {
        return true;
    };
    let b = pk::feed_result(
        c.slot,
        food.item_id,
        a.reliability_up_rate,
        super::feed_remaining(a),
        a.rank,
    );
    w.send(sid, b);
    calc(w, c.partner);
    basic_detail(w, sid);
    pc_calc(w, pc, false);
    // saved here so `nextfeedtime` survives a crash
    save(w, c.partner);
    if food.item_id == 168500107 {
        crate::pc::actor::title_process(w, pc, 29, 1);
    }
    true
}

/// Teaches the partner the cube of `cube_item`, consuming the item when `consume` is set.
pub fn learn_partner_cube(w: &mut World, pc: ActorKey, cube_item: u32, consume: bool) -> bool {
    let msg = |w: &mut World, m: &str| {
        sys_pc(w, pc, m);
        false
    };
    let Some(c) = gpet(w, pc) else {
        return msg(w, "Equip or summon a partner before using this act cube.");
    };
    if items().get(cube_item).is_none() {
        return msg(w, "Partner act cube item data was not found.");
    }
    let Some(q) = gd().partners.cubes.get_cube_item_id(cube_item) else {
        return msg(w, "This item is not registered as a partner act cube.");
    };
    let Some(a) = partner_ref(w, c.partner) else {
        return false;
    };
    let sys_id = a.base_data.as_ref().map_or(0, |d| d.partner_system_id);
    if q.system_id != 0 && u16::from(q.system_id) != sys_id {
        return msg(
            w,
            "このスキルキューブは現在のパートナーの系統では習得できません。",
        );
    }
    if q.partner_rank != 0 && a.rank < q.partner_rank {
        return msg(
            w,
            &fmt(
                "パートナーランク{0}以上で習得できます。(現在: {1})",
                &[&q.partner_rank, &a.rank],
            ),
        );
    }
    if q.reliability != 0 && a.reliability < q.reliability {
        return msg(
            w,
            &fmt(
                "信頼度{0}以上で習得できます。(現在: {1})",
                &[&q.reliability, &a.reliability],
            ),
        );
    }
    if q.rebirth != 0 && !a.rebirth {
        return msg(w, "転生後に習得できるスキルキューブです。");
    }
    let learned = "This skill cube has already been learned.";
    let list = match q.kind() {
        Some(PartnerCubeType::Condition) => Some(&a.equipcubes_condition),
        Some(PartnerCubeType::Action) => Some(&a.equipcubes_action),
        Some(PartnerCubeType::ActiveSkill) => Some(&a.equipcubes_activeskill),
        Some(PartnerCubeType::PassiveSkill) => {
            let l = &a.equipcubes_passiveskill;
            if l.len() >= 5 {
                return msg(w, "パッシブスキルは最大5つまで習得できます。");
            }
            let same = l
                .iter()
                .filter_map(|&u| gd().partners.cubes.get_cube_unique_id(u))
                .any(|o| q.skill_id != 0 && o.skill_id == q.skill_id);
            if same {
                return msg(
                    w,
                    &fmt("Same category passive [{0}] already learned.", &[&q.name]),
                );
            }
            Some(l)
        }
        None => None,
    };
    if list.is_some_and(|l| l.contains(&q.unique_id)) {
        return msg(w, learned);
    }
    let (kind, uid, name) = (q.kind(), q.unique_id, q.name.clone());
    if let Some(a) = partner_mut(w, c.partner) {
        match kind {
            Some(PartnerCubeType::Condition) => a.equipcubes_condition.push(uid),
            Some(PartnerCubeType::Action) => a.equipcubes_action.push(uid),
            Some(PartnerCubeType::ActiveSkill) => a.equipcubes_activeskill.push(uid),
            Some(PartnerCubeType::PassiveSkill) => a.equipcubes_passiveskill.push(uid),
            None => {}
        }
    }
    if consume {
        crate::item::delete_item_id(w, pc, cube_item, 1, true);
    }
    set_partner_skills(w, c.partner);
    apply_passive_cubes(w, c.partner);
    sys_pc(w, pc, &format!("Skill cube [{name}] learned successfully!"));
    if let Some(sid) = w.session_of(pc) {
        ai_open(w, sid);
    }
    save(w, c.partner);
    true
}

/// Item use of a partner action cube; the item is consumed.
pub fn on_partner_cube_learn(w: &mut World, pc: ActorKey, item_id: u32) {
    learn_partner_cube(w, pc, item_id, true);
}

/// Unlocks an extra AI slot (contract item).
pub fn on_ai_slot_release(w: &mut World, pc: ActorKey) -> bool {
    let Some(c) = gpet(w, pc) else {
        sys_pc(
            w,
            pc,
            "Equip or summon a partner before using this contract.",
        );
        return false;
    };
    let Some(a) = partner_mut(w, c.partner) else {
        return false;
    };
    let m = if a.ai_slot_count < 10 {
        a.ai_slot_count = 10;
        "Custom AI 1 slots unlocked: now up to 10."
    } else if !a.custom_ai2_unlocked {
        sys_pc(
            w,
            pc,
            "Custom AI 1 slots are already fully unlocked. Unlock Custom AI 2 first to expand its slots.",
        );
        return false;
    } else if a.ai_slot_count_2 < 10 {
        a.ai_slot_count_2 = 10;
        "Custom AI 2 slots unlocked: now up to 10."
    } else {
        sys_pc(w, pc, "Both AI pages already have all 10 slots unlocked.");
        return false;
    };
    after_unlock(w, c, m);
    true
}

fn after_unlock(w: &mut World, c: Ctx, m: &str) {
    save(w, c.partner);
    if let Some(sid) = w.session_of(c.pc) {
        super::send_pet_basic_info(w, sid);
        ai_open(w, sid);
        sys(w, sid, m);
    }
}

/// Unlocks the second custom AI (contract item).
pub fn on_custom_ai2_release(w: &mut World, pc: ActorKey) -> bool {
    let Some(c) = gpet(w, pc) else {
        sys_pc(
            w,
            pc,
            "Equip or summon a partner before using this contract.",
        );
        return false;
    };
    let Some(a) = partner_mut(w, c.partner) else {
        return false;
    };
    if a.custom_ai2_unlocked {
        sys_pc(w, pc, "Custom AI 2 is already unlocked for this partner.");
        return false;
    }
    a.custom_ai2_unlocked = true;
    after_unlock(w, c, "Custom AI 2 unlocked for this partner.");
    true
}

/// Summons the partner of the PET item. The record comes from the store; a miss (or apid 0) is created/loaded off
/// the lock and the summon re-runs after re-checking the PET item.
pub fn send_partner(w: &mut World, pc: ActorKey, item_slot: u32) {
    let Some(item) = w
        .pc(pc)
        .ok()
        .and_then(|p| p.inventory.get_item(item_slot))
        .cloned()
    else {
        return;
    };
    if item.change_mode
        || item.change_mode2
        || item.base_data(items()).item_type != ItemType::PARTNER
    {
        return;
    }
    let Some(rec) = w
        .partner
        .store
        .get(&item.actor_partner_id)
        .filter(|_| item.actor_partner_id != 0)
        .cloned()
    else {
        load_then_summon(w, pc, item_slot, item);
        return;
    };
    let Some(mut a) = ActorPartner::from_record(&gd().partners, items(), &item, rec) else {
        return;
    };
    let Ok(p) = w.pc(pc) else { return };
    let (map, x, y, speed) = (p.map_id, p.x, p.y, p.speed());
    let feeding = a.next_feed_time > now();
    if !feeding {
        a.reliability_up_rate = 100;
    }
    a.base.range = 500;
    (a.base.map_id, a.base.x, a.base.y) = (map, x, y);
    a.owner = Some(pc);
    a.online = true;
    a.base.invisible = false;
    // born cubes; the AI half (born skills, `set_partner_skills`) runs once the AI is in `rt`
    let born: Vec<u32> = a
        .base_data
        .as_ref()
        .map(|d| d.born_cubes.clone())
        .unwrap_or_default();
    for id in born.into_iter().filter_map(|i| u16::try_from(i).ok()) {
        let Some(q) = gd().partners.cubes.get_cube_unique_id(id) else {
            continue;
        };
        let l = match q.kind() {
            Some(PartnerCubeType::Condition) => &mut a.equipcubes_condition,
            Some(PartnerCubeType::Action) => &mut a.equipcubes_action,
            Some(PartnerCubeType::ActiveSkill) => &mut a.equipcubes_activeskill,
            Some(PartnerCubeType::PassiveSkill) => &mut a.equipcubes_passiveskill,
            None => continue,
        };
        if !l.contains(&id) {
            l.push(id);
        }
    }
    let k =
        crate::world::actors::insert_actor(w, Actor::Partner(Box::new(a)), HandlerKind::Partner);
    if let Ok(p) = w.pc_mut(pc) {
        p.partner = Some(k);
    }
    // AI mode 1 when the item's pet has no partner AI entry
    let mode = gd()
        .partner_ai
        .get(item.base_data(items()).pet_id)
        .map_or_else(crate::hooks::PartnerAiMode::default, |m| {
            crate::hooks::PartnerAiMode {
                ai: m.ai,
                event_attacking: m.event_attacking.clone(),
                event_attacking_skill_rate: m.event_attacking_skill_rate,
                event_master_combat: m.event_master_combat.clone(),
                event_master_combat_skill_rate: m.event_master_combat_skill_rate,
                is_an_ai: m.is_an_ai,
            }
        });
    if !crate::world::actors::register_actor(w, k, map) {
        crate::world::actors::drop_actor(w, k);
        if let Ok(p) = w.pc_mut(pc) {
            p.partner = None;
        }
        return;
    }
    let Some(k) = crate::world::actors::current_key(w, k) else {
        return;
    };
    // registering hides the actor and assigns its id; the AI is made from the final key, or its runner finds nothing
    if let Ok(a) = w.actor_mut(k) {
        a.invisible = false;
    }
    if let Ok(p) = w.pc_mut(pc) {
        p.partner = Some(k);
    }
    let ai = (crate::hooks::hooks().partner_ai.new_partner_ai)(k, pc, mode);
    if let Ok(rt) = w.actor_rt_mut(k) {
        rt.partner_ai = ai;
    }
    // attack skills, born skills (AI half), then the AI starts
    set_partner_skills(w, k);
    born_skills(w, k);
    with_partner_ai(w, k, |ai, w| ai.start(w));
    crate::world::visibility::on_actor_visibility_change(w, k);
    crate::world::visibility::send_visible_actors_to_actor(w, k);
    let owner = super::owner_info(w, Some(pc));
    if partner_ref(w, k).is_some_and(|a| a.level() < 1) {
        if let Some(a) = partner_mut(w, k) {
            a.set_level(1);
        }
        w.flush_events();
    }
    let Some(a) = partner_mut(w, k) else { return };
    a.base.hp = a.base.max_hp;
    if a.base_data.as_ref().is_some_and(|d| d.has_wiki_stats) {
        super::status::calc_partner_status(a, owner, items());
        (a.base.hp, a.base.sp, a.base.mp) = (a.base.max_hp, a.base.max_sp, a.base.max_mp);
    } else {
        super::status::fallback_stats(a, owner);
    }
    a.base.set_speed(speed);
    let next_feed = super::feed_remaining(a);
    if feeding && next_feed > 0 {
        tasks::start_feed(
            w,
            k,
            next_feed.saturating_mul(1000).min(i32::MAX as u32) as i32,
        );
    }
    tasks::start_partner_tasks(w, k);
    apply_passive_cubes(w, k);
    let Some(a) = partner_mut(w, k) else { return };
    a.auto_feed_enabled = false;
    if a.is_injured
        && let Some(start) = a.injury_start_time
    {
        let remaining = 600_000i64 - (now() - start).num_milliseconds();
        if remaining > 0 {
            a.base.buff.set(BuffFlag::INJURED, true);
            super::add_other(w, k, "PartnerInjuryDebuff", remaining as u64);
        } else {
            a.is_injured = false;
            a.injury_start_time = None;
            a.base.buff.set(BuffFlag::INJURED, false);
            let name = a.name.clone();
            save(w, k);
            if let Some(t) = crate::l10n::strings().partner_recovered {
                sys_pc(w, pc, &fmt(t, &[&name]));
            }
        }
    }
    if let Ok(p) = w.pc_mut(pc) {
        p.c_int
            .0
            .insert("LastPartnerEquipTick".into(), super::tick());
    }
}

/// The AI attack list and the `skills` UI list from the active-skill cubes. Nothing happens without an AI.
pub fn set_partner_skills(w: &mut World, k: ActorKey) {
    let Some(a) = partner_ref(w, k) else { return };
    let cubes = a.equipcubes_activeskill.clone();
    let born = a.base_data.as_ref().map(|d| d.born_skills.clone()).unwrap_or_default();
    let ids: Vec<u32> = cubes.iter().filter_map(|&c| gd().partners.cubes.get_cube_unique_id(c)).map(|q| q.skill_id).collect();
    let ready = with_partner_ai(w, k, |ai, _| {
        let m = ai.mode_mut();
        // security: with no active-skill cube left only born skills stay, so a deleted last cube's skill is uncastable
        if cubes.is_empty() {
            m.event_attacking.retain(|e| born.contains(&e.0));
            return;
        }
        m.event_attacking.clear();
        for &id in &ids {
            // a duplicate skill id is skipped; the rest are still added
            if !m.event_attacking.iter().any(|e| e.0 == id) {
                m.event_attacking.push((id, 20));
            }
            m.event_attacking_skill_rate = 60;
        }
    });
    if ready.is_none() {
        return;
    }
    let Some(a) = partner_mut(w, k) else { return };
    a.skills.clear();
    for id in ids.into_iter().filter(|&i| i > 0) {
        if !a.skills.contains_key(&id)
            && let Some(s) = gd().skills.get_skill(id, 1)
        {
            a.skills.insert(id, s);
        }
    }
}

/// Born skills join the AI attack list with weight 20, rate 60. The born cubes are added by `send_partner` itself.
fn born_skills(w: &mut World, k: ActorKey) {
    let born = partner_ref(w, k).and_then(|a| a.base_data.as_ref()).map(|d| d.born_skills.clone()).unwrap_or_default();
    if born.is_empty() {
        return;
    }
    with_partner_ai(w, k, |ai, _| {
        let m = ai.mode_mut();
        for id in born {
            if !m.event_attacking.iter().any(|e| e.0 == id) {
                m.event_attacking.push((id, 20));
                m.event_attacking_skill_rate = 60;
            }
        }
    });
}

/// Creates (apid 0) and/or loads the record without the lock, then summons if the PET item is unchanged.
fn load_then_summon(w: &mut World, pc: ActorKey, slot: u32, item: lumeris_db::item::Item) {
    let Some(d) = gd()
        .partners
        .get_partner_data(item.base_data(items()).pet_id)
        .cloned()
    else {
        return;
    };
    let apid = item.actor_partner_id;
    let dbq = w.db.clone();
    w.spawn.db_then(
        move |db| {
            Box::pin(async move {
                dbq.barrier().await;
                let apid = if apid == 0 {
                    db.create_partner(&lumeris_db::persist::PartnerRow::new_for_item(&d))
                        .await
                        .ok()?
                } else {
                    apid
                };
                let rec = db.get_partner(apid).await.ok()??;
                Some((apid, rec))
            })
        },
        move |w: &mut World, r: Option<(u32, PartnerRecord)>| {
            let Some((apid, rec)) = r else { return };
            let Some(it) = w
                .pc_mut(pc)
                .ok()
                .and_then(|p| p.inventory.get_item_mut(slot))
            else {
                return;
            };
            if it.id != item.id || (it.actor_partner_id != 0 && it.actor_partner_id != apid) {
                return;
            }
            it.actor_partner_id = apid;
            w.partner.store.insert(apid, rec);
            if w.pc(pc).is_ok_and(|p| p.partner.is_none()) {
                send_partner(w, pc, slot);
            }
        },
    );
}

/// Stops the summoned partner's AI and tasks, saves it and removes it.
pub fn delete_partner(w: &mut World, pc: ActorKey) {
    let Some(k) = super::summoned(w, pc) else {
        if let Ok(p) = w.pc_mut(pc) {
            p.partner = None;
        }
        return;
    };
    if let Ok(rt) = w.actor_rt_mut(k)
        && let Some(mut ai) = rt.partner_ai.take()
    {
        ai.pause(w);
        ai.set_activated(false);
    }
    for t in ["Feed", "TalkAtFreeTime", "IdleWhisper", "Recover"] {
        w.remove_task(k, t);
    }
    save(w, k);
    // no partner chat memory is kept, so nothing is flushed
    crate::world::actors::drop_actor(w, k);
    if let Ok(p) = w.pc_mut(pc) {
        p.partner = None;
    }
}

/// Deploys the summoned partner as a capture unit: the partner is dismissed (and saved), a unit copy of it is spawned
/// at the PC with AI mode 1, the unit bonus is added to the PC (the "PartnerUnit" addition) and the PC is in capture
/// mode until [`deactivate_unit_mode`]. False without a summoned partner or in capture mode.
pub fn send_partner_as_unit(w: &mut World, pc: ActorKey) -> bool {
    let Some(k) = super::summoned(w, pc) else { return false };
    let Ok(p) = w.pc(pc) else { return false };
    if p.is_in_capture_mode {
        return false;
    }
    let (map, x, y) = (p.map_id, p.x, p.y);
    let Some(mut unit) = partner_ref(w, k).map(lumeris_db::actor::ActorPartnerUnit::from_partner) else {
        return false;
    };
    delete_partner(w, pc);
    (unit.map_id, unit.x, unit.y, unit.range) = (map, x, y, 500);
    unit.owner = Some(pc);
    unit.base.base.invisible = false;
    // the unit gets the partner's computed stats; without them it would spawn with 0 max HP
    let owner = super::owner_info(w, Some(pc));
    if unit.base_data.as_ref().is_some_and(|d| d.has_wiki_stats) {
        super::status::calc_partner_status(&mut unit.base, owner, items());
    } else {
        super::status::fallback_stats(&mut unit.base, owner);
    }
    unit.base.base.hp = unit.max_hp;
    // the bonus reads the computed stats of the unit, so a partner's attack and defence carry over to its owner
    let bonus = unit_bonus(&unit.base, unit.unit_level);
    let (name, lv) = (unit.name.clone(), unit.unit_level);
    let k = crate::world::actors::insert_actor(w, Actor::PartnerUnit(Box::new(unit)), HandlerKind::Partner);
    if !crate::world::actors::register_actor(w, k, map) {
        crate::world::actors::drop_actor(w, k);
        return false;
    }
    let Some(k) = crate::world::actors::current_key(w, k) else { return false };
    let ai = (crate::hooks::hooks().partner_ai.new_partner_ai)(k, pc, crate::hooks::PartnerAiMode::default());
    if let Ok(rt) = w.actor_rt_mut(k) {
        rt.partner_ai = ai;
    }
    with_partner_ai(w, k, |ai, w| ai.start(w));
    // registering hides the actor; the summon shows it again
    if let Ok(a) = w.actor_mut(k) {
        a.invisible = false;
    }
    if let Ok(p) = w.pc_mut(pc) {
        (p.partner_unit, p.is_in_capture_mode) = (Some(k), true);
    }
    crate::world::visibility::on_actor_visibility_change(w, k);
    crate::world::visibility::send_visible_actors_to_actor(w, k);
    crate::combat::additions::apply(w, pc, unit_bonus_addition(bonus));
    sys_pc(w, pc, &format!("Partner {name} deployed as Unit (Lv{lv})!"));
    true
}

/// The name of the unit bonus addition on the PC.
pub const UNIT_BONUS: &str = "PartnerUnit";

/// The bonus a capture unit gives its owner while it is deployed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnitBonus {
    pub hp: i32,
    pub mp: i32,
    pub sp: i32,
    pub atk: i32,
    pub matk: i32,
    pub def: i32,
    pub mdef: i32,
    pub s_hit: i32,
    pub l_hit: i32,
    pub s_avoid: i32,
    pub l_avoid: i32,
    pub crit_rate: u8,
    pub crit_avoid: u8,
}

/// Per unit type (by partner system id 1-13): HP, MP, SP as (base, per unit level / 10), then the ATK, MATK, DEF and
/// MDEF shares of the partner's max_atk1, max_matk, def_add and mdef_add. Any other id is a beginner unit.
type UnitType = ((f32, f32), (f32, f32), (f32, f32), [f64; 4]);

#[rustfmt::skip]
const UNIT_TYPES: [UnitType; 13] = [
    ((20.0, 50.0), (3.0, 15.0), (1.0, 2.0), [0.05, 0.03, 0.05, 0.03]),      // 1 dog
    ((20.0, 80.0), (4.0, 16.0), (2.0, 8.0), [0.06, 0.04, 0.06, 0.04]),      // 2 bird
    ((100.0, 250.0), (50.0, 50.0), (50.0, 50.0), [0.10, 0.10, 0.10, 0.10]), // 3 human
    ((100.0, 200.0), (70.0, 100.0), (90.0, 60.0), [0.08, 0.08, 0.08, 0.08]), // 4 bug
    ((350.0, 350.0), (70.0, 100.0), (120.0, 80.0), [0.10, 0.08, 0.10, 0.08]), // 5 machine
    ((100.0, 250.0), (40.0, 100.0), (50.0, 50.0), [0.08, 0.10, 0.08, 0.10]), // 6 plant
    ((100.0, 250.0), (20.0, 70.0), (50.0, 70.0), [0.08, 0.08, 0.08, 0.08]), // 7 tiny
    ((100.0, 250.0), (40.0, 100.0), (20.0, 50.0), [0.10, 0.10, 0.10, 0.10]), // 8 nekomata
    ((100.0, 250.0), (20.0, 50.0), (20.0, 50.0), [0.08, 0.08, 0.08, 0.08]), // 9 automata
    ((100.0, 250.0), (20.0, 50.0), (6.0, 15.0), [0.08, 0.05, 0.08, 0.05]),  // 10 animal
    ((40.0, 60.0), (40.0, 100.0), (70.0, 50.0), [0.06, 0.10, 0.06, 0.10]),  // 11 magic beast
    ((40.0, 100.0), (40.0, 100.0), (20.0, 50.0), [0.06, 0.12, 0.06, 0.12]), // 12 magic user
    ((100.0, 250.0), (70.0, 30.0), (70.0, 30.0), [0.08, 0.10, 0.08, 0.10]), // 13 mandrake
];

/// The unit bonus of partner `p` at unit level `unit_lv`, from its unit type, reliability, rank and computed status.
pub fn unit_bonus(p: &ActorPartner, unit_lv: u8) -> UnitBonus {
    let rel = f32::from(p.reliability) / 10.0;
    let rank = 1.0 + f32::from(p.rank) * 0.1;
    let lv = f32::from(unit_lv) / 10.0;
    let mult = rel * rank * lv;
    let s = &p.status;
    let sys = p.base_data.as_ref().map_or(0, |d| d.partner_system_id);
    let share = |v: f64, r: f64| (v * r * f64::from(mult)) as i32;
    let (hp, mp, sp, [atk, matk, def, mdef]) = match UNIT_TYPES.get(usize::from(sys).wrapping_sub(1)) {
        Some(&(hp, mp, sp, r)) => (
            hp,
            mp,
            sp,
            [
                share(f64::from(s.max_atk1), r[0]),
                share(f64::from(s.max_matk), r[1]),
                share(f64::from(s.def_add), r[2]),
                share(f64::from(s.mdef_add), r[3]),
            ],
        ),
        // a beginner unit adds a flat 2 per point of the multiplier
        None => ((100.0, 250.0), (40.0, 100.0), (40.0, 100.0), [(2.0 * mult) as i32; 4]),
    };
    let pool = |(base, per): (f32, f32)| (base + per * lv) as i32;
    let crit = (30.0 * rel * rank) as u8; // saturates at 255
    UnitBonus {
        hp: pool(hp),
        mp: pool(mp),
        sp: pool(sp),
        atk,
        matk,
        def,
        mdef,
        s_hit: share(f64::from(s.hit_melee), 0.08),
        l_hit: share(f64::from(s.hit_ranged), 0.08),
        s_avoid: share(f64::from(s.avoid_melee), 0.08),
        l_avoid: share(f64::from(s.avoid_ranged), 0.08),
        crit_rate: crit,
        crit_avoid: crit,
    }
}

/// Adds (`sign` 1) or takes back (`sign` -1) the unit bonus through the status `*_skill` fields, so every status
/// recalculation keeps it.
fn add_unit_bonus(s: &mut lumeris_db::status::Status, b: &UnitBonus, sign: i32) {
    let f = |v: &mut i16, x: i32| *v = v.wrapping_add(x.wrapping_mul(sign).clamp(i16::MIN.into(), i16::MAX.into()) as i16);
    f(&mut s.hp_skill, b.hp);
    f(&mut s.mp_skill, b.mp);
    f(&mut s.sp_skill, b.sp);
    for v in [
        &mut s.min_atk1_skill,
        &mut s.max_atk1_skill,
        &mut s.min_atk2_skill,
        &mut s.max_atk2_skill,
        &mut s.min_atk3_skill,
        &mut s.max_atk3_skill,
    ] {
        f(v, b.atk);
    }
    f(&mut s.min_matk_skill, b.matk);
    f(&mut s.max_matk_skill, b.matk);
    f(&mut s.def_add_skill, b.def);
    f(&mut s.mdef_add_skill, b.mdef);
    f(&mut s.hit_melee_skill, b.s_hit);
    f(&mut s.hit_ranged_skill, b.l_hit);
    f(&mut s.avoid_melee_skill, b.s_avoid);
    f(&mut s.avoid_ranged_skill, b.l_avoid);
    f(&mut s.cri_skill, b.crit_rate.into());
    f(&mut s.criavd_skill, b.crit_avoid.into());
}

struct UnitBonusBeh(UnitBonus);

impl crate::combat::additions::Behavior for UnitBonusBeh {
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut crate::combat::additions::AdditionCore) {
        if let Ok(x) = w.actor_mut(a) {
            add_unit_bonus(&mut x.status, &self.0, 1);
        }
    }
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut crate::combat::additions::AdditionCore) {
        if let Ok(x) = w.actor_mut(a) {
            add_unit_bonus(&mut x.status, &self.0, -1);
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// The untimed "PartnerUnit" addition carrying `b`: its start adds the bonus, its end takes back exactly that much.
fn unit_bonus_addition(b: UnitBonus) -> crate::combat::additions::Buff {
    use crate::combat::additions::{AdditionCore, BaseKind, Buff, Class};
    let mut buff = Buff::new(AdditionCore::new(UNIT_BONUS, BaseKind::Buff, None, i32::MAX, i32::MAX), Class::Custom(UNIT_BONUS));
    buff.beh.push(Box::new(UnitBonusBeh(b)));
    buff
}

/// Ends capture mode: the unit leaves the map and its bonus leaves the PC. With `completed` (a cleared capture) the
/// deployed partner gets `100 × unit level × minutes deployed / 10` level exp and `50 × unit level` trust exp, once.
/// Nothing outside capture mode.
pub fn deactivate_unit_mode(w: &mut World, pc: ActorKey, completed: bool) {
    let Ok(p) = w.pc_mut(pc) else { return };
    if !p.is_in_capture_mode {
        return;
    }
    let k = p.partner_unit.take();
    p.is_in_capture_mode = false;
    crate::combat::additions::remove(w, pc, UNIT_BONUS);
    let Some(k) = k.and_then(|k| crate::world::actors::current_key(w, k)) else { return };
    let unit = match w.resolve(k).map(|a| &a.actor) {
        Some(Actor::PartnerUnit(u)) => Some((u.actor_partner_id, u.unit_level, u.capture_start_time)),
        _ => None,
    };
    if let Ok(rt) = w.actor_rt_mut(k)
        && let Some(mut ai) = rt.partner_ai.take()
    {
        ai.pause(w);
        ai.set_activated(false);
    }
    crate::world::actors::drop_actor(w, k);
    if let (true, Some((apid, lv, start))) = (completed, unit) {
        let minutes = (now() - start).num_milliseconds() as f64 / 60_000.0;
        let exp = (100.0 * f64::from(lv) * (minutes / 10.0)) as u64;
        let rel = 50 * u32::from(lv);
        grant_capture_reward(w, pc, apid, exp, rel);
    }
}

/// The capture reward goes to the deployed partner: through the partner exp rules when it is summoned again, else
/// straight onto its stored record.
fn grant_capture_reward(w: &mut World, pc: ActorKey, apid: u32, exp: u64, rel: u32) {
    let summoned = super::summoned(w, pc).and_then(|k| partner_ref(w, k)).is_some_and(|p| p.actor_partner_id == apid);
    if summoned {
        crate::combat::partner_exp::apply_partner_lv_exp(w, pc, exp, true);
        crate::combat::partner_exp::apply_partner_reliability_exp(w, pc, rel, true, lumeris_db::global::Race::NONE);
    } else if let Some(mut rec) = w.partner.store.get(&apid).cloned() {
        // limit: the stored record gets the base amounts without the exp boosts, and its level and trust rise at the
        // partner's next exp gain; apply the full rules here once records can level up unsummoned.
        rec.row.exp = rec.row.exp.saturating_add(exp / 10);
        rec.row.texp = rec.row.texp.saturating_add(u64::from(rel));
        super::save_record(w, rec);
    } else {
        // the deployed partner's record is saved into the store at deploy, so a miss means the item is gone
        return;
    }
    sys_pc(w, pc, &format!("Capture cleared! Unit gained {exp} EXP and {rel} reliability EXP."));
}

/// Removes the PC's capture unit and its bonus and ends capture mode, without a reward. Called on logout and map
/// change, so a unit never outlives its owner's stay on the map.
pub fn delete_unit(w: &mut World, pc: ActorKey) {
    deactivate_unit_mode(w, pc, false);
}

/// Resets a partner record for transfer; returns (level, rebirth) of the record. A record not in the store is reset
/// in the DB job itself (load, reset, save) and `None` is returned.
pub fn reset_for_transfer(w: &mut World, partner_id: u32) -> Option<(u8, bool)> {
    if partner_id == 0 {
        return None;
    }
    let Some(rec) = w.partner.store.get_mut(&partner_id) else {
        let dbq = w.db.clone();
        w.db.push(crate::db_writer::DbJob::Write {
            name: "reset_partner",
            run: Box::new(move |db| {
                let _ = &dbq;
                Box::pin(async move {
                    if let Some(mut r) = db.get_partner(partner_id).await? {
                        reset_record(&mut r);
                        db.save_partner(&r).await?;
                    }
                    Ok(())
                })
            }),
        });
        return None;
    };
    reset_record(rec);
    let (lv, rb) = (rec.row.lv, rec.row.rb);
    let rec = rec.clone();
    super::save_record(w, rec);
    // no partner chat memory is kept, so nothing is cleared
    Some((lv, rb))
}

fn reset_record(r: &mut PartnerRecord) {
    let row = &mut r.row;
    (
        row.rank,
        row.rankexp,
        row.tlv,
        row.texp,
        row.reliabilityuprate,
        row.exp,
    ) = (1, 0, 0, 0, 100, 0);
    // the minimum timestamp is stored as the column default
    row.nextfeedtime = chrono::NaiveDate::from_ymd_opt(2000, 1, 1)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .unwrap_or_default();
    row.perkspoints = 0;
    (
        row.perk0, row.perk1, row.perk2, row.perk3, row.perk4, row.perk5,
    ) = (0, 0, 0, 0, 0, 0);
    (row.aimode, row.basicai1, row.basicai2) = (1, 0, 0);
    (row.injured, row.injury_start) = (false, None);
    r.ai.clear();
    r.cubes.clear();
    r.equips.clear();
}

/// Whether the stored partner record is reborn (read by the item skill code).
pub fn partner_rebirth(w: &World, partner_id: u32) -> bool {
    w.partner.store.get(&partner_id).is_some_and(|r| r.row.rb)
}

/// Partner rebirth (script call).
pub fn rebirth(w: &mut World, pc: ActorKey) -> bool {
    let Some(c) = gpet(w, pc) else { return false };
    let Some(a) = partner_ref(w, c.partner) else {
        return false;
    };
    if a.rebirth || a.level() < 110 {
        return false;
    }
    let Ok(p) = w.pc(pc) else { return false };
    if p.race == lumeris_db::global::PcRace::Dem && !p.buff.test(BuffFlag::Reborn) {
        sys_pc(w, pc, "You must be reborn to rebirth your partner.");
        return false;
    }
    if p.race != lumeris_db::global::PcRace::Dem && p.level() < 110 {
        sys_pc(w, pc, "You must be level 110 to rebirth your partner.");
        return false;
    }
    let Some(a) = partner_mut(w, c.partner) else {
        return false;
    };
    a.rebirth = true;
    a.exp = 0;
    // the whole perk sum is refunded, not truncated to a byte
    a.perk_point = rebirth_perk_points(a.perk_point, perks(a));
    set_perks(a, [0; 6]);
    a.set_level(1);
    w.flush_events();
    calc(w, c.partner);
    if let Some(a) = partner_mut(w, c.partner) {
        (a.base.hp, a.base.mp, a.base.sp) = (a.base.max_hp, a.base.max_mp, a.base.max_sp);
    }
    w.flush_events();
    if let Some(it) = w
        .pc_mut(pc)
        .ok()
        .and_then(|p| p.inventory.get_item_mut(c.slot))
    {
        it.partner_level = 1;
        it.partner_rebirth = 1;
    }
    crate::item::send_item_info(w, pc, c.slot, true);
    save(w, c.partner);
    if let Some(sid) = w.session_of(pc) {
        basic_detail(w, sid);
    }
    crate::world::broadcast::send_effect(w, c.partner, 9964);
    true
}

pub fn rebirth_perk_points(point: u16, perks: [u8; 6]) -> u16 {
    perks
        .iter()
        .fold(point, |a, &p| a.saturating_add(u16::from(p)))
}

/// Restores the summoned partner's mood by `amount`, up to 100.
pub fn restore_mood(w: &mut World, pc: ActorKey, amount: u8) {
    let Some(k) = super::summoned(w, pc) else {
        return;
    };
    let Some(a) = partner_mut(w, k) else { return };
    let old = a.mood;
    a.mood = old.saturating_add(amount).min(100);
    if a.mood > old {
        let m = fmt(
            "Partner {0}'s mood has been restored. ({1} → {2})",
            &[&a.name, &old, &a.mood],
        );
        sys_pc(w, pc, &m);
        save(w, k);
    }
}

/// Summoned talk after the PET equip.
pub fn talking_summoned(w: &mut World, pc: ActorKey) {
    if let Some(sid) = w.session_of(pc) {
        super::partner_talking(w, sid, super::TalkEvent::SUMMONED, 100, 0);
    }
}

/// Partner whisper about a rare item: a no-op, no partner chat is sent.
pub fn rare_item_whisper(w: &mut World, pc: ActorKey, item_name: &str, price: u32) {
    let _ = (w, pc, item_name, price);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perk_confirm_caps_at_100() {
        let (mut point, mut v) = (3u16, [99, 0, 0, 0, 0, 0]);
        confirm_perks(&mut point, &mut v, [5, 0, 0, 0, 0, 0]);
        assert_eq!((v[0], point), (100, 2));
    }

    #[test]
    fn rebirth_perk_return_full_sum() {
        assert_eq!(rebirth_perk_points(0, [100, 100, 100, 0, 0, 0]), 300);
    }
}
