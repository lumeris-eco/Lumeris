//! Equip, unequip and move, with the item skills and pets that come with them.

use lumeris_db::actor::{Actor, ActorPet};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{DemForm, PcJob, PcRace, PossessionPosition};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::Item;
use lumeris_db::item::data::ItemType;
use lumeris_db::item::types::{ContainerType, EquipSlot};
use lumeris_db::persist::{CharSave, SaveScope};

use super::{attack_type, cap, equip_result, items, player_info, send_pc, sysmsg};
use crate::combat::additions::{end_and_remove, end_only, remove};
use crate::db_writer::DbJob;
use crate::events::{EventType, MapEventArgs, PossessionArg, SkillArg};
use crate::hooks::hooks;
use crate::packets::item as pk;
use crate::packets::world::item as pw;
use crate::status_calc::calc_status;
use crate::world::World;
use crate::world::actors::{delete_actor, drop_actor, insert_actor};
use crate::world::broadcast::broadcast;
use crate::world::HandlerKind;

/// The stealth ends of equip and drop. intentional: Hiding and Cloaking end without being removed.
pub(crate) fn end_stealth_keep_hiding(w: &mut World, pc: ActorKey, fish: bool) {
    end_and_remove(w, pc, "Meditatioon");
    end_only(w, pc, "Hiding");
    end_only(w, pc, "Cloaking");
    if fish {
        end_and_remove(w, pc, "fish");
    }
    end_and_remove(w, pc, "IAmTree");
    end_and_remove(w, pc, "Invisible");
}

/// The stealth ends of a move: every one ended and removed; fishing goes on.
fn end_stealth(w: &mut World, pc: ActorKey) {
    for n in ["Meditatioon", "Hiding", "Cloaking", "IAmTree", "Invisible"] {
        end_and_remove(w, pc, n);
    }
}

fn base(i: &Item) -> &'static lumeris_db::item::ItemData {
    i.base_data(items())
}

fn ty(i: &Item) -> ItemType {
    base(i).item_type
}

fn slots(i: &Item) -> &'static [EquipSlot] {
    base(i).equip_slots()
}

fn eq(w: &World, pc: ActorKey, s: EquipSlot) -> Option<Item> {
    w.pc(pc).ok()?.inventory.equipment(s).cloned()
}

/// The equip requirement check: 0 = may equip, else the error code sent to the client.
pub fn check_equip_requirement(w: &World, pc: ActorKey, item: &Item) -> i32 {
    let Ok(p) = w.pc(pc) else { return -2 };
    let b = base(item);
    use BuffFlag as B;
    if [B::Dead, B::Confused, B::Frozen, B::Paralysis, B::Sleep, B::Stone, B::Stun].iter().any(|f| p.buff.test(*f)) {
        return -3;
    }
    let rh = p.inventory.equipment(EquipSlot::RightHand).map(ty);
    let lh_possessed = p.inventory.equipment(EquipSlot::LeftHand).is_some_and(|i| i.possessioned_actor.is_some());
    use ItemType as T;
    match b.item_type {
        T::ARROW => {
            if rh != Some(T::BOW) {
                return -6;
            }
            if lh_possessed {
                return -10;
            }
        }
        T::BULLET => {
            if !matches!(rh, Some(T::GUN | T::RIFLE | T::DUALGUN)) {
                return -7;
            }
            if lh_possessed {
                return -10;
            }
        }
        _ => {}
    }
    if item.durability < 1 && item.max_durability >= 1 {
        return -12;
    }
    for (have, need, r) in [
        (p.str, b.possible_str, -16),
        (p.dex, b.possible_dex, -19),
        (p.agi, b.possible_agi, -20),
        (p.vit, b.possible_vit, -18),
        (p.int, b.possible_int, -21),
        (p.mag, b.possible_mag, -17),
    ] {
        if have < need {
            return r;
        }
    }
    if !b.race.get(p.race as usize).copied().unwrap_or(false) {
        return -13;
    }
    if !b.gender.get(p.gender as usize).copied().unwrap_or(false) {
        return -14;
    }
    let lv = i32::from(p.level());
    let need = i32::from(b.possible_lv);
    if if p.rebirth() { lv < need - 10 } else { lv < need } {
        return -15;
    }
    if matches!(b.item_type, T::RIDE_PET | T::RIDE_PARTNER) && p.marionette.is_some() {
        return -2;
    }
    let s = b.equip_slots();
    let skill = if s.contains(&EquipSlot::RightHand) || s.contains(&EquipSlot::LeftHand) { 990 } else { 991 };
    if p.skills3.contains_key(&skill) {
        return 0;
    }
    if !b.item_type.is_parts() && p.race != PcRace::Dem {
        let dual: Vec<PcJob> = gd()
            .econ
            .dual_job
            .info(p.dual_job_id)
            .filter(|_| p.dual_job_id != 0)
            .map(|d| [d.base_job, d.expert_job, d.technical_job, d.chronicle_job].map(|j| PcJob(u16::from(j))).to_vec())
            .unwrap_or_default();
        let fails = |j: PcJob| !b.can_equip_job(j);
        if p.job_joint == PcJob::NONE {
            if fails(p.job) && dual.iter().all(|d| fails(*d)) {
                return -2;
            }
        } else if fails(p.job_joint) && !dual.is_empty() && dual.iter().all(|d| fails(*d)) {
            // intentional: a joint job with no dual job passes on a mismatch
            return -2;
        }
    }
    if p.race == PcRace::Dem && (p.form == DemForm::Machina) != b.item_type.is_parts() {
        return -29;
    }
    if b.possible_rebirth && (!p.rebirth() || p.job != p.job_3()) {
        return -31;
    }
    0
}

/// Grants the item's skills: skill 2443 for a reborn partner (the item's own flag counts, the record may not be
/// loaded yet), the possible skill, and the passive at a level equal
/// to the number of worn items granting it (max 5).
pub fn add_item_skills(w: &mut World, pc: ActorKey, item: &Item) {
    let b = base(item);
    let skills = &gd().skills;
    if b.item_type == ItemType::PARTNER
        && (item.partner_rebirth != 0 || crate::partner::partner::partner_rebirth(w, item.actor_partner_id))
        && let Some(s) = skills.get_skill(2443, 1)
        && let Ok(p) = w.pc_mut(pc)
        && !p.skills.contains_key(&2443)
    {
        p.skills.insert(2443, s);
    }
    let possible = u32::from(b.possible_skill);
    if possible != 0
        && let Some(s) = skills.get_skill(possible, 1)
        && let Ok(p) = w.pc_mut(pc)
        && !p.skills.contains_key(&possible)
    {
        p.skills.insert(possible, s);
    }
    let passive = b.passive_skill;
    if passive != 0 {
        let id = u32::from(passive);
        let lv = w.pc(pc).map_or(0, |p| {
            EquipSlot::ALL
                .iter()
                .zip(p.inventory.equipments())
                .filter(|(s, e)| e.as_ref().is_some_and(|e| base(e).passive_skill == passive && slots(e).first() == Some(s)))
                .count()
                .min(5) as u8
        });
        if let Some(s) = skills.get_skill(id, lv) {
            let active = s.data.active;
            if let Ok(p) = w.pc_mut(pc) {
                p.skills.remove(&id);
                if lv > 0 {
                    p.skills.insert(id, s.clone());
                }
            }
            if lv > 0 && !active {
                let mut arg = SkillArg { skill: Some(s), ..Default::default() };
                (hooks().skill.skill_cast)(w, pc, pc, &mut arg);
            }
        }
        (hooks().skill.cast_passive_skills)(w, pc);
    }
}

/// Removes the item's skills. intentional: the passive goes even if another worn item still grants it.
pub fn clean_item_skills(w: &mut World, pc: ActorKey, item: &Item) {
    let b = base(item);
    if b.item_type == ItemType::PARTNER
        && (item.partner_rebirth != 0 || crate::partner::partner::partner_rebirth(w, item.actor_partner_id))
        && let Ok(p) = w.pc_mut(pc)
    {
        p.skills.remove(&2443);
    }
    if b.possible_skill != 0
        && let Ok(p) = w.pc_mut(pc)
    {
        p.skills.remove(&u32::from(b.possible_skill));
    }
    if b.passive_skill != 0 && gd().skills.get_skill(u32::from(b.passive_skill), 1).is_some() {
        if let Ok(p) = w.pc_mut(pc) {
            p.skills.remove(&u32::from(b.passive_skill));
        }
        (hooks().skill.cast_passive_skills)(w, pc);
    }
}

/// Creates the item's pet as the PC's pet (not spawned). The pet clamps the item's stats, which are written back.
fn make_pet(w: &mut World, pc: ActorKey, item: &Item) -> Option<ActorKey> {
    let mut it = item.clone();
    let mut pet = ActorPet::new(&gd().mobs, base(item).pet_id, &mut it)?;
    if let Ok(p) = w.pc_mut(pc)
        && let Some(stored) = p.inventory.get_item_mut(item.slot)
    {
        stored.stats = it.stats;
    }
    pet.owner_pc = Some(pc);
    let k = insert_actor(w, Actor::Pet(Box::new(pet)), HandlerKind::Pet);
    if let Some(old) = w.pc_mut(pc).ok().and_then(|p| p.pet.replace(k)) {
        drop_actor(w, old);
    }
    Some(k)
}

/// Creates the pet of a pet item; back demons and ride pets/partners get none here.
pub fn send_pet(w: &mut World, pc: ActorKey, item: &Item) {
    if !matches!(ty(item), ItemType::BACK_DEMON | ItemType::RIDE_PET | ItemType::RIDE_PARTNER) {
        make_pet(w, pc, item);
    }
}

/// Removes the PC's partner, or else its pet actor.
pub fn delete_pet(w: &mut World, pc: ActorKey) {
    let Ok(p) = w.pc_mut(pc) else { return };
    if let Some(partner) = p.partner.take() {
        delete_actor(w, partner);
        return;
    }
    let Some(pet) = p.pet.take() else { return };
    if w.resolve(pet).is_some_and(|a| a.rt.handler == HandlerKind::Pet) {
        (hooks().ai.pause)(w, pet);
        delete_actor(w, pet);
    }
    drop_actor(w, pet);
}

/// Clears the pet of a riding PC: the ride pet is never spawned, so its actor is only dropped.
fn unride(w: &mut World, pc: ActorKey) {
    let ride = w.pc(pc).is_ok_and(|p| crate::pc::ride_pet(w, p));
    if ride && let Some(pet) = w.pc_mut(pc).ok().and_then(|p| p.pet.take()) {
        drop_actor(w, pet);
    }
}

/// The partner possession position of an equip slot (selects the `possession_partner_slot_id_in_*` field and the
/// `possession_partner_item_slot` key).
fn partner_slot(s: EquipSlot) -> Option<PossessionPosition> {
    Some(match s {
        EquipSlot::UpperBody => PossessionPosition::Chest,
        EquipSlot::RightHand => PossessionPosition::RightHand,
        EquipSlot::LeftHand => PossessionPosition::LeftHand,
        EquipSlot::ChestAcce => PossessionPosition::Neck,
        _ => return None,
    })
}

fn partner_slot_id(p: &lumeris_db::actor::ActorPc, pos: PossessionPosition) -> &u32 {
    match pos {
        PossessionPosition::Chest => &p.possession_partner_slot_id_in_clothes,
        PossessionPosition::RightHand => &p.possession_partner_slot_id_in_right_hand,
        PossessionPosition::LeftHand => &p.possession_partner_slot_id_in_left_hand,
        _ => &p.possession_partner_slot_id_in_accesory,
    }
}

/// Every BAG item to BODY (handbag/backpack removal).
fn empty_bag(w: &mut World, pc: ActorKey, bag: ContainerType) {
    while let Some(i) = w.pc(pc).ok().and_then(|p| p.inventory.get_container(bag).first().cloned()) {
        let before = w.pc(pc).map_or(0, |p| p.inventory.get_container(bag).len());
        item_move_sub(w, pc, &i, ContainerType::Body, i.stack);
        // a move the inventory refuses must not spin forever
        if w.pc(pc).map_or(0, |p| p.inventory.get_container(bag).len()) >= before {
            break;
        }
    }
}

fn move_to_body(w: &mut World, pc: ActorKey, s: EquipSlot, clean: bool) {
    if let Some(i) = eq(w, pc, s) {
        if clean {
            clean_item_skills(w, pc, &i);
        }
        item_move_sub(w, pc, &i, ContainerType::Body, i.stack);
    }
}

fn remove_move_ups(w: &mut World, pc: ActorKey) {
    for n in ["MoveUp2", "MoveUp3", "MoveUp4", "MoveUp5"] {
        remove(w, pc, n);
    }
}

/// Unequips the item in `s`: cleans its skills, removes its dummies and moves it to BODY.
pub fn on_item_unequip(w: &mut World, pc: ActorKey, s: EquipSlot) {
    let Some(ori) = eq(w, pc, s) else { return };
    clean_item_skills(w, pc, &ori);
    for &i in slots(&ori) {
        match eq(w, pc, i) {
            Some(e) if e.stack == 0 => {
                if let Ok(p) = w.pc_mut(pc) {
                    p.inventory.remove_equipment(i);
                }
            }
            Some(e) => item_move_sub(w, pc, &e, ContainerType::Body, e.stack),
            None => {}
        }
    }
}

/// False (and error -10) while a PC possesses the item.
fn possession_free(w: &mut World, pc: ActorKey, i: &Item) -> bool {
    if i.possessioned_actor.is_some() {
        equip_result(w, pc, 0xFFFF_FFFF, ContainerType::None, -10);
        return false;
    }
    true
}

/// Equips the item at `slot`. Also called by possession and scripts.
pub fn equip(w: &mut World, pc: ActorKey, slot: u32) {
    use ItemType as T;
    // stealth ends; regeneration, possession prep and the listed tasks stop
    end_stealth_keep_hiding(w, pc, true);
    for t in ["Regeneration", "Scorponok", "FreeFire"] {
        w.remove_task(pc, t);
    }
    if w.remove_task(pc, "Possession")
        && let Ok(p) = w.pc_mut(pc)
        && p.buff.test(BuffFlag::GetReadyPossession)
    {
        p.buff.set(BuffFlag::GetReadyPossession, false);
        broadcast(w, EventType::BuffChange, None, pc, true);
    }
    // a missing item sends nothing; DEM parts have their own equip
    let Some(item) = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot).cloned()) else { return };
    let mut count = item.stack;
    let race = w.pc(pc).map_or(PcRace::None, |p| p.race);
    if ty(&item).is_parts() && race == PcRace::Dem {
        crate::content::dem::parts_equip(w, pc, slot);
        return;
    }
    // requirements (GM level 200 and above skips them)
    let gm = w.session_of(pc).and_then(|s| w.sessions.get(&s)).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level);
    // the 30 s partner lock is checked first and for the new partner only, not in the worn-item recheck below
    let r = if gm >= 200 {
        0
    } else if ty(&item) == T::PARTNER && crate::partner::partner::equip_locked(w, pc) {
        -33
    } else {
        check_equip_requirement(w, pc, &item)
    };
    if r < 0 {
        equip_result(w, pc, 0xFFFF_FFFF, ContainerType::None, r as i8);
        return;
    }
    // target slots, without duplicates
    let t = ty(&item);
    let mut targets: Vec<EquipSlot> = Vec::new();
    for s in slots(&item) {
        if !targets.contains(s) {
            targets.push(*s);
        }
    }
    let Some(&first) = targets.first() else { return };
    // free the target slots: possession checks, partner possession, ammo, weapons, bags, pets
    for &i in &targets {
        let Some(occupant) = eq(w, pc, i) else { continue };
        for &j in slots(&occupant) {
            let Some(ori) = eq(w, pc, j) else { continue };
            if !possession_free(w, pc, &ori) {
                return;
            }
            if ty(&ori).need_ammo()
                && let Some(lh) = eq(w, pc, EquipSlot::LeftHand)
                && !possession_free(w, pc, &lh)
            {
                return;
            }
        }
        if let Some(pos) = partner_slot(i) {
            if let Ok(p) = w.pc_mut(pc) {
                match pos {
                    PossessionPosition::Chest => p.possession_partner_slot_id_in_clothes = 0,
                    PossessionPosition::RightHand => p.possession_partner_slot_id_in_right_hand = 0,
                    PossessionPosition::LeftHand => p.possession_partner_slot_id_in_left_hand = 0,
                    _ => p.possession_partner_slot_id_in_accesory = 0,
                }
                p.possession_partner_item_slot.remove(&pos);
            }
            crate::partner::possession::recalc_possession_bonus(w, pc);
        }
        if t.is_ammo() {
            if let Some(lh) = eq(w, pc, EquipSlot::LeftHand) {
                if lh.id != item.id {
                    clean_item_skills(w, pc, &lh);
                    item_move_sub(w, pc, &lh, ContainerType::Body, lh.stack);
                } else if u32::from(lh.stack) + u32::from(count) > 999 {
                    count = 999u16.saturating_sub(lh.stack);
                }
            }
        } else if matches!(t, T::CARD | T::THROW) {
            if let Some(rh) = eq(w, pc, EquipSlot::RightHand) {
                if rh.id != item.id {
                    on_item_unequip(w, pc, EquipSlot::RightHand);
                } else if u32::from(rh.stack) + u32::from(count) > 999 {
                    count = 999u16.saturating_sub(rh.stack);
                }
            }
        } else if t.need_ammo() {
            let want = if t == T::BOW { T::ARROW } else { T::BULLET };
            if eq(w, pc, EquipSlot::LeftHand).is_some_and(|lh| ty(&lh) != want) {
                on_item_unequip(w, pc, EquipSlot::LeftHand);
            }
            on_item_unequip(w, pc, EquipSlot::RightHand);
        } else {
            // stop once slot `i` has emptied mid-loop; skip a missing dummy
            for &j in slots(&occupant) {
                if eq(w, pc, i).is_none() {
                    break;
                }
                let Some(ori) = eq(w, pc, j) else { continue };
                let ot = ty(&ori);
                if matches!(j, EquipSlot::RightHand | EquipSlot::LeftHand) {
                    if ot == T::HANDBAG {
                        empty_bag(w, pc, ContainerType::RightBag);
                    } else if ot == T::LEFT_HANDBAG {
                        empty_bag(w, pc, ContainerType::LeftBag);
                    }
                    if ot.need_ammo() && t != ot {
                        move_to_body(w, pc, EquipSlot::LeftHand, true);
                    }
                    if let Some(rh) = eq(w, pc, EquipSlot::RightHand)
                        && slots(&item).contains(&EquipSlot::LeftHand)
                    {
                        let rt = ty(&rh);
                        if matches!(rt, T::DUALGUN | T::GUN | T::RIFLE) && t != T::BULLET || rt == T::BOW && t != T::ARROW {
                            move_to_body(w, pc, EquipSlot::RightHand, true);
                        }
                    }
                } else {
                    if j == EquipSlot::Pet {
                        if w.pc(pc).is_ok_and(|p| p.pet.is_some()) {
                            unride(w, pc);
                            delete_pet(w, pc);
                        }
                        if w.pc(pc).is_ok_and(|p| p.partner.is_some()) {
                            crate::partner::partner::delete_partner(w, pc);
                        }
                    }
                    if base(&ori).joint_job != PcJob::NONE
                        && let Ok(p) = w.pc_mut(pc)
                    {
                        p.job_joint = PcJob::NONE;
                    }
                    if ot == T::BACK_DEMON {
                        remove_move_ups(w, pc);
                    }
                    if ot == T::BACKPACK {
                        empty_bag(w, pc, ContainerType::BackBag);
                    }
                }
                if let Some(e) = eq(w, pc, j) {
                    clean_item_skills(w, pc, &ori);
                    item_move_sub(w, pc, &e, ContainerType::Body, e.stack);
                }
            }
        }
    }
    // a bow or gun and its ammo must match
    let rh_type = eq(w, pc, EquipSlot::RightHand).map(|i| ty(&i));
    if t.need_ammo() {
        let want = if t == T::BOW { T::ARROW } else { T::BULLET };
        if rh_type.is_some_and(|r| r != want) {
            move_to_body(w, pc, EquipSlot::RightHand, true);
        }
    } else if targets.contains(&EquipSlot::LeftHand) && !t.is_ammo() && rh_type.is_some_and(|r| r.need_ammo()) {
        if let Some(rh) = eq(w, pc, EquipSlot::RightHand) {
            clean_item_skills(w, pc, &rh);
        }
        // without a left-hand item there is nothing to clean
        if let Some(lh) = eq(w, pc, EquipSlot::LeftHand) {
            clean_item_skills(w, pc, &lh);
        }
        move_to_body(w, pc, EquipSlot::RightHand, false);
    }
    // nothing left to move (the worn stack is full)
    if count == 0 {
        return;
    }
    // move the item into its first slot
    let dst = first.container();
    // a partial ARROW/BULLET top-up from a bag goes through move_item, so no stack is lowered without the move
    let moved = w.pc_mut(pc).ok().and_then(|p| {
        let src = p.inventory.get_container_type(item.slot);
        p.inventory.move_item(src, item.slot, dst, i32::from(count), items())
    });
    // security: a failed move stops here, so no dummies, skills or joint job are granted for an item that is not
    // worn
    if moved.is_none() {
        return;
    }
    let full = count >= item.stack;
    // only a whole-stack move: on a partial move `item.slot` is the part left in the bag
    let started = full && !item.rental && start_first_equip_rental(w, pc, item.slot, item.id);
    if full {
        if let Ok(p) = w.pc_mut(pc) {
            crate::status_calc::calc_range(p);
        }
        equip_result(w, pc, item.slot, dst, 0);
        if started {
            super::send_item_info(w, pc, item.slot, true);
        }
    } else {
        let rest = w.pc(pc).ok().and_then(|p| p.inventory.get_item(item.slot)).map_or(0, |i| i.stack);
        send_pc(w, pc, pw::item_count_update(item.slot, rest));
    }
    // the stack an ammo, card or `THROW` item merged into takes the moved item's slot on a full move
    let hand = match t {
        T::ARROW | T::BULLET => Some(EquipSlot::LeftHand),
        T::CARD | T::THROW => Some(EquipSlot::RightHand),
        _ => None,
    };
    if let Some(h) = hand
        && let Ok(p) = w.pc_mut(pc)
        && let Some(e) = p.inventory.equipment_mut(h)
    {
        if full {
            e.slot = item.slot;
        }
        let (s, n) = (e.slot, e.stack);
        send_pc(w, pc, pw::item_count_update(s, n));
    }
    // stack-0 dummies in the other slots
    for s in &slots(&item)[1..] {
        let mut dummy = item.clone_item();
        dummy.stack = 0;
        if let Ok(p) = w.pc_mut(pc) {
            let _ = p.inventory.add_item(s.container(), dummy, items());
        }
    }
    // attack type and passives
    let all = slots(&item);
    if all.contains(&EquipSlot::RightHand) {
        attack_type(w, pc);
        (hooks().skill.cast_passive_skills)(w, pc);
    }
    if all.contains(&EquipSlot::LeftHand) {
        (hooks().skill.cast_passive_skills)(w, pc);
    }
    (hooks().skill.check_buff_valid)(w, pc);
    // pets and partners
    match t {
        T::PET | T::PET_NEKOMATA => send_pet(w, pc, &item),
        T::PARTNER => {
            crate::partner::partner::send_partner(w, pc, item.slot);
            if let Ok(p) = w.pc_mut(pc)
                && let Some(e) = p.inventory.equipment_mut(EquipSlot::Pet)
            {
                e.actor_partner_id = item.actor_partner_id;
            }
            calc_status(w, pc);
            crate::partner::partner::talking_summoned(w, pc);
        }
        _ => {}
    }
    // ride pets
    if matches!(t, T::RIDE_PET | T::RIDE_PARTNER | T::RIDE_PET_ROBOT) && !ride(w, pc, &item) {
        // intentional: the robot without skill 132 returns before the status update and the equip broadcast
        return;
    }
    // joint job
    let jj = base(&item).joint_job;
    if jj != PcJob::NONE
        && let Ok(p) = w.pc_mut(pc)
    {
        p.job_joint = jj;
    }
    // possession by another PC
    if let Some(c) = item.possessioned_actor {
        possession_done(w, pc, c);
    }
    // item skills, status and the equip broadcast
    add_item_skills(w, pc, &item);
    calc_status(w, pc);
    player_info(w, pc);
    broadcast(w, EventType::ChangeEquip, None, pc, true);
    // unequip every worn item that now fails its requirements
    let bad: Vec<u32> = EquipSlot::ALL
        .iter()
        .filter_map(|s| eq(w, pc, *s))
        .filter(|e| e.stack != 0 && check_equip_requirement(w, pc, e) != 0)
        .map(|e| e.slot)
        .collect();
    for s in bad {
        on_item_move(w, pc, s, ContainerType::Body as u8, 1, false);
    }
}

/// Starts the rental time of a first-equip rental item (`first_equip_rental_minutes`) at `slot`; true when started.
/// From then on it is a rental: it cannot be dropped or stored, and it expires.
fn start_first_equip_rental(w: &mut World, pc: ActorKey, slot: u32, id: u32) -> bool {
    let Some(min) = super::first_equip_rental_minutes(id) else { return false };
    let Some(e) = w.pc_mut(pc).ok().and_then(|p| p.inventory.get_item_mut(slot)) else { return false };
    e.rental = true;
    e.rental_time = crate::packets::item::rental_time_in(min);
    true
}

/// The ride-pet part of `equip`; false = `equip` stops before the status update.
fn ride(w: &mut World, pc: ActorKey, item: &Item) -> bool {
    let Some(pet) = make_pet(w, pc, item) else { return true };
    let robot = match w.resolve(pet).map(|a| &a.actor) {
        Some(a @ Actor::Pet(_)) => crate::combat::skill_util::check_mob_type(a, "MACHINE_RIDE_ROBOT"),
        _ => false,
    };
    let has = |p: &lumeris_db::actor::ActorPc, id: u32| {
        p.skills2_2.contains_key(&id) || p.dual_job_skills.iter().any(|s| s.id() == id)
    };
    if robot && !w.pc(pc).is_ok_and(|p| has(p, 132)) {
        return false;
    }
    let machine = !robot
        && match w.resolve(pet).map(|a| &a.actor) {
            Some(a @ Actor::Pet(_)) => crate::combat::skill_util::check_mob_type(a, "MACHINE_RIDE"),
            _ => false,
        };
    let Ok(p) = w.pc_mut(pc) else { return true };
    if !p.c_int.contains_key("PC_HUNMAN_HP") {
        p.c_int["PC_HUNMAN_HP"] = p.hp as i32;
    }
    let lv = p
        .skills3
        .get(&987)
        .map(|s| s.level)
        .into_iter()
        .chain(p.dual_job_skills.iter().filter(|s| s.id() == 987).map(|s| s.level))
        .max();
    let f = match lv {
        Some(l) if robot => Some(1.0 + (f32::from(l) - 1.0) * 0.05),
        Some(l) if machine => Some(0.25 + f32::from(l) * 0.01),
        _ => None,
    };
    let (mh, mm, ms, st) = (p.max_hp, p.max_mp, p.max_sp, (*p.status).clone());
    let speed = crate::config::cfg().speed;
    p.set_speed(speed);
    if let Some(Actor::Pet(pa)) = w.resolve_mut(pet).map(|a| &mut a.actor) {
        pa.ride = true;
        pa.max_hp = 2000;
        if let Some(f) = f {
            let m = |x: u32| (x as f32 * f) as u16 as u32;
            pa.max_hp = pa.max_hp.wrapping_add(m(mh));
            pa.max_mp = pa.max_mp.wrapping_add(m(mm));
            pa.max_sp = pa.max_sp.wrapping_add(m(ms));
            let s = &mut pa.status;
            let u = |x: u16| (f32::from(x) * f) as u16;
            for (a, b) in [
                (&mut s.min_atk1, st.min_atk1),
                (&mut s.max_atk1, st.max_atk1),
                (&mut s.min_atk2, st.min_atk2),
                (&mut s.max_atk2, st.max_atk2),
                (&mut s.min_atk3, st.min_atk3),
                (&mut s.max_atk3, st.max_atk3),
                (&mut s.min_matk, st.min_matk),
                (&mut s.max_matk, st.max_matk),
                (&mut s.hit_melee, st.hit_melee),
                (&mut s.hit_ranged, st.hit_ranged),
                (&mut s.avoid_melee, st.avoid_melee),
                (&mut s.avoid_ranged, st.avoid_ranged),
            ] {
                *a = a.wrapping_add(u(b));
            }
            let cap_add = |a: &mut u16, b: u16, cap: f32| {
                *a = if f32::from(*a) + f32::from(b) * f > cap { cap as u16 } else { a.wrapping_add(u(b)) };
            };
            cap_add(&mut s.def, st.def, 90.0);
            cap_add(&mut s.mdef, st.mdef, 90.0);
            s.def_add = s.def_add.wrapping_add((f32::from(st.def_add) * f) as i16);
            s.mdef_add = s.mdef_add.wrapping_add((f32::from(st.mdef_add) * f) as i16);
            let cap_i = |a: &mut i16, b: i16| {
                *a = if f32::from(*a) + f32::from(b) * f > 800.0 { 800 } else { a.wrapping_add((f32::from(b) * f) as i16) };
            };
            cap_i(&mut s.aspd, st.aspd);
            cap_i(&mut s.cspd, st.cspd);
        }
    }
    if let Some(sid) = w.session_of(pc) {
        crate::partner::send_pet_basic_info(w, sid);
        crate::partner::send_pet_detail_info(w, sid);
    }
    true
}

/// The possession part of `equip`: the item is possessed by another PC (`c`); links them and tells both.
fn possession_done(w: &mut World, pc: ActorKey, c: lumeris_db::ids::CharId) {
    let Some(&o) = w.pc_by_char.get(&c) else { return };
    let to = w.resolve(pc).map_or(0, |a| a.actor.actor_id.0);
    let Ok(op) = w.pc_mut(o) else { return };
    op.possession_target = to;
    let arg = PossessionArg {
        from_id: op.actor_id.0,
        to_id: to,
        result: op.possession_position as i32,
        ..Default::default()
    };
    let pos = op.possession_position;
    // only the possessor's character row is saved here, not its account row
    let save = CharSave::capture(op, SaveScope { item_info: false, full_info: false }, &gd().maps);
    w.db.push(DbJob::SaveChar(Box::new(save), None));
    let s = crate::l10n::strings();
    let name = match pos {
        PossessionPosition::RightHand => s.possession_right,
        PossessionPosition::LeftHand => s.possession_left,
        PossessionPosition::Neck => s.possession_neck,
        PossessionPosition::Chest => s.possession_armor,
        _ => Some(""),
    }
    .unwrap_or("");
    if let Some(text) = s.possession_done.and_then(|f| crate::l10n::fmt_net(f, &[&name])) {
        sysmsg(w, pc, &text);
        if w.pc(o).is_ok_and(|p| p.online) {
            sysmsg(w, o, &text);
        }
    }
    broadcast(w, EventType::Possession, Some(&MapEventArgs::Possession(arg)), pc, true);
}

/// Cancels the partner possession of every slot of `item` that has one (the partner module owns the cancel); true
/// if any. The item stays equipped: a second click unequips it.
fn cancel_partner_possession(w: &mut World, pc: ActorKey, item: &Item) -> bool {
    let Ok(p) = w.pc(pc) else { return false };
    let pos: Vec<PossessionPosition> =
        slots(item).iter().filter_map(|s| partner_slot(*s)).filter(|pos| *partner_slot_id(p, *pos) != 0).collect();
    for &x in &pos {
        crate::partner::possession::cancel_partner(w, pc, x as u8);
    }
    !pos.is_empty()
}

/// Moves an item to container `target`; `possession_remove` is a move forced by the end of a possession.
pub fn on_item_move(w: &mut World, pc: ActorKey, slot: u32, target: u8, count: u16, possession_remove: bool) {
    use ItemType as T;
    end_stealth(w, pc);
    // a missing item: nothing happens
    let Some(item) = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot).cloned()) else { return };
    if target >= ContainerType::Head as u8 {
        send_pc(w, pc, pk::container_change(item.slot, -3, ContainerType::None));
        return;
    }
    // non-bag targets (such as 0/1) are refused before any unequip side effect, so they never destroy the item
    let dst = ContainerType::from_i32(i32::from(target)).filter(|c| c.is_bag());
    let Some(dst) = dst else {
        if let Ok(p) = w.pc_mut(pc) {
            p.inventory.purge_zero_stack_body();
        }
        cap(w, pc);
        return;
    };
    let src = w.pc(pc).map_or(ContainerType::OtherWarehouse, |p| p.inventory.get_container_type(item.slot));
    if src.is_equip() {
        if item.possessioned_actor.is_some() && !possession_remove {
            send_pc(w, pc, pk::container_change(item.slot, -4, ContainerType::None));
            return;
        }
        if !possession_remove && cancel_partner_possession(w, pc, &item) {
            return;
        }
        if w.pc(pc).is_ok_and(|p| p.race == PcRace::Dem && p.form == DemForm::Machina) {
            send_pc(w, pc, pk::container_change(item.slot, -10, ContainerType::None));
            return;
        }
        if possession_remove {
            return;
        }
        let all = slots(&item);
        let t = ty(&item);
        if all.len() > 1 {
            for &s in all {
                match eq(w, pc, s) {
                    Some(e) if e.stack == 0 => {
                        if let Ok(p) = w.pc_mut(pc) {
                            p.inventory.remove_equipment(s);
                        }
                    }
                    Some(e) => item_move_sub(w, pc, &e, ContainerType::Body, e.stack),
                    None => {}
                }
            }
        } else {
            if all.first() == Some(&EquipSlot::Pet) {
                if w.pc(pc).is_ok_and(|p| p.pet.is_some()) {
                    delete_pet(w, pc);
                }
                if w.pc(pc).is_ok_and(|p| p.partner.is_some()) {
                    crate::partner::partner::delete_partner(w, pc);
                }
                calc_status(w, pc);
            }
            match t {
                T::BACKPACK => empty_bag(w, pc, ContainerType::BackBag),
                T::HANDBAG => empty_bag(w, pc, ContainerType::RightBag),
                T::LEFT_HANDBAG => empty_bag(w, pc, ContainerType::LeftBag),
                _ => {}
            }
            if t.need_ammo() {
                move_to_body(w, pc, EquipSlot::LeftHand, false);
            }
        }
        if base(&item).joint_job != PcJob::NONE
            && let Ok(p) = w.pc_mut(pc)
        {
            p.job_joint = PcJob::NONE;
        }
        if t == T::BACK_DEMON {
            remove_move_ups(w, pc);
        }
    }
    let holder = match dst {
        ContainerType::BackBag => Some(EquipSlot::Back),
        ContainerType::RightBag => Some(EquipSlot::RightHand),
        ContainerType::LeftBag => Some(EquipSlot::LeftHand),
        _ => None,
    };
    if let Some(h) = holder
        && eq(w, pc, h).is_none_or(|e| base(&e).volume_up == 0)
    {
        return;
    }
    // `item` is the copy read before the unequip; after a multi-slot unequip its slot names the new BODY entry
    item_move_sub(w, pc, &item, dst, count);
}

/// Moves `count` of `item` to `dst` and sends the result packets, with the unequip side effects.
pub fn item_move_sub(w: &mut World, pc: ActorKey, item: &Item, dst: ContainerType, count: u16) {
    let items = items();
    clean_item_skills(w, pc, item);
    let t = ty(item);
    if matches!(t, ItemType::RIDE_PET | ItemType::RIDE_PARTNER) {
        calc_status(w, pc);
        if let Ok(p) = w.pc_mut(pc) {
            if !p.c_int.contains_key("PC_HUNMAN_HP") {
                p.c_int["PC_HUNMAN_HP"] = 99;
            }
            p.hp = p.c_int["PC_HUNMAN_HP"] as u32;
            p.c_int.remove("PC_HUNMAN_HP");
        }
    }
    let slot = item.slot;
    let Ok(p) = w.pc_mut(pc) else { return };
    let src = p.inventory.get_container_type(slot);
    let if_unequip = src.is_equip();
    let full = count == 0 || count >= p.inventory.get_item(slot).map_or(item.stack, |i| i.stack);
    let added = p.inventory.move_item(src, slot, dst, i32::from(count), items);
    let last = p.inventory.last_item().and_then(|s| p.inventory.get_item(s).cloned());
    if let (Some(added), Some(last)) = (added, last) {
        if full {
            if last.slot == slot {
                if !if_unequip {
                    // intentional: the moved item is sent with stack = count
                    let mut shown = last.clone();
                    shown.stack = count;
                    send_pc(w, pc, pw::item_delete(slot));
                    send_pc(w, pc, pk::item_add(slot, dst, &shown, items));
                    send_pc(w, pc, pk::container_change(slot, 0, dst));
                } else {
                    send_pc(w, pc, pk::container_change(slot, 0, dst));
                    if let Ok(p) = w.pc_mut(pc) {
                        crate::status_calc::calc_range(p);
                    }
                    if slots(item).contains(&EquipSlot::RightHand) {
                        attack_type(w, pc);
                        (hooks().skill.cast_passive_skills)(w, pc);
                    }
                    equip_result(w, pc, 0xFFFF_FFFF, ContainerType::None, 1);
                    broadcast(w, EventType::ChangeEquip, None, pc, true);
                    if slots(item).first() == Some(&EquipSlot::Pet) {
                        unride(w, pc);
                    }
                    calc_status(w, pc);
                    player_info(w, pc);
                }
            } else {
                // intentional: a stacked merge re-sends the item add of the merge target
                send_pc(w, pc, pw::item_delete(slot));
                if added.slot != slot {
                    send_pc(w, pc, pw::item_count_update(added.slot, added.stack));
                    send_pc(w, pc, pk::item_add(last.slot, dst, &last, items));
                } else {
                    send_pc(w, pc, pw::item_count_update(last.slot, last.stack));
                }
            }
        } else {
            let rest = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).map_or(0, |i| i.stack);
            send_pc(w, pc, pw::item_count_update(slot, rest));
            if last.stack == count {
                send_pc(w, pc, pk::item_add(last.slot, dst, &last, items));
            } else {
                send_pc(w, pc, pw::item_count_update(last.slot, last.stack));
            }
        }
    }
    if let Ok(p) = w.pc_mut(pc) {
        p.inventory.purge_zero_stack_body();
    }
    cap(w, pc);
}
