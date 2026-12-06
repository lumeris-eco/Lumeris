//! Pets and pet growth.

use lumeris_db::actor::{Actor, ActorPet};
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{EquipSlot, ItemType};

use super::items;
use super::status::item_stat as st;
use crate::packets::partner as pk;
use crate::world::{HandlerKind, World};

/// Creates the pet object of the equipped pet item without spawning it; back demons and riding pets/partners get none.
pub fn send_pet(w: &mut World, pc: ActorKey) {
    let Ok(p) = w.pc_mut(pc) else { return };
    let Some(item) = p.inventory.equipment_mut(EquipSlot::Pet) else {
        return;
    };
    let ty = item.base_data(items()).item_type;
    if matches!(
        ty,
        ItemType::BACK_DEMON | ItemType::RIDE_PET | ItemType::RIDE_PARTNER
    ) {
        return;
    }
    let pet_id = item.base_data(items()).pet_id;
    let Some(mut pet) = ActorPet::new(&gd().mobs, pet_id, item) else {
        return;
    };
    pet.owner_pc = Some(pc);
    let k = crate::world::actors::insert_actor(w, Actor::Pet(Box::new(pet)), HandlerKind::Pet);
    if let Ok(p) = w.pc_mut(pc) {
        p.pet = Some(k);
    }
}

/// Removes the pet only; a partner is removed by `delete_partner`, which also does its cleanup.
pub fn delete_pet(w: &mut World, pc: ActorKey) {
    let Some(k) = w.pc_mut(pc).ok().and_then(|p| p.pet.take()) else {
        return;
    };
    if let Ok(rt) = w.actor_rt_mut(k) {
        rt.ai = None;
    }
    crate::world::actors::drop_actor(w, k);
}

/// What triggers a pet growth roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PetGrowthReason {
    PhysicalBeenHit,
    MagicalBeenHit,
    UseSkill,
    PhysicalHit,
    SkillHit,
    CriticalHit,
    ItemRecover,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Hp,
    Atk,
    HitMelee,
    HitRanged,
    Aspd,
    Def,
    MDef,
    AvoidMelee,
    AvoidRanged,
    Matk,
    HitMagic,
    Cspd,
    MpRecover,
    Critical,
    AvoidCri,
    AvoidMagic,
    Recover,
}

/// Grow type values sent in the pet grow packet.
fn grow_type(r: Row) -> u32 {
    match r {
        Row::Hp => 0,
        Row::Atk => 4,
        Row::Matk => 7,
        Row::Def => 8,
        Row::MDef => 9,
        Row::HitMelee => 10,
        Row::HitRanged => 11,
        Row::HitMagic => 12,
        Row::AvoidMelee => 13,
        Row::AvoidRanged => 14,
        Row::AvoidMagic => 15,
        Row::Critical => 16,
        Row::AvoidCri => 17,
        Row::Recover => 18,
        Row::MpRecover => 19,
        Row::Aspd => 21,
        Row::Cspd => 22,
    }
}

/// The rows of (ride, reason); one is drawn uniformly with `rnd(0, len - 1)`.
fn table(ride: bool, reason: PetGrowthReason) -> &'static [Row] {
    use PetGrowthReason as R;
    use Row::*;
    match (ride, reason) {
        (false, R::PhysicalBeenHit | R::MagicalBeenHit) => {
            &[Hp, Atk, HitMelee, HitRanged, Aspd, Def, MDef, AvoidMelee, AvoidRanged]
        }
        (false, R::UseSkill) => &[Matk, HitMagic, Cspd],
        (false, R::PhysicalHit) => &[Hp, Def, AvoidMelee, AvoidRanged],
        (false, R::SkillHit) => &[Hp, MDef, MpRecover, AvoidRanged, Def, AvoidMagic],
        (true, R::PhysicalBeenHit) => &[
            Hp, HitMelee, HitRanged, Aspd, Matk, HitMagic, Cspd, Aspd, Atk, Critical, AvoidCri,
            Def, MDef, AvoidMelee, AvoidRanged,
        ],
        (true, R::UseSkill) => &[HitMagic, Matk, Cspd, MDef, MpRecover, Def, AvoidMagic],
        (true, R::ItemRecover) => &[Hp, MpRecover, Recover],
        _ => &[],
    }
}

/// Pet growth for `reason`: a 5% roll (15% riding) picks one row of `table`; that stat grows by 1 while under its
/// limit.
pub fn process_pet_growth(w: &mut World, actor: ActorKey, reason: PetGrowthReason) {
    let Some(Actor::Pet(pet)) = w.resolve(actor).map(|a| &a.actor) else {
        return;
    };
    let (ride, pet_id) = (pet.ride, pet.actor_id.0);
    // a missing owner or missing limits return before anything changes
    let (Some(owner), Some(lim)) = (pet.owner_pc, pet.limits.clone()) else {
        return;
    };
    if !w.pc(owner).is_ok_and(|p| p.online) {
        return;
    }
    if w.pc(owner)
        .ok()
        .and_then(|p| p.inventory.equipment(EquipSlot::Pet))
        .is_none()
    {
        return;
    }
    // intentional: the rate depends only on `ride`, not on the reason
    let rate = if ride { 15 } else { 5 };
    if w.rnd(0, 99) >= rate {
        return;
    }
    let rows = table(ride, reason);
    let row = match i32::try_from(rows.len()) {
        Ok(n) if n > 0 => usize::try_from(w.rnd(0, n - 1)).ok().and_then(|i| rows.get(i).copied()),
        _ => None,
    };
    let Some(item) = w
        .pc_mut(owner)
        .ok()
        .and_then(|p| p.inventory.equipment_mut(EquipSlot::Pet))
    else {
        return;
    };
    item.refine = 1;
    let s = &mut item.stats;
    let ok = |v: i64, cur: i16| v > i64::from(cur);
    let mut grow = Row::Hp;
    let applied = match row {
        Some(Row::Hp) if ok(i64::from(lim.hp), s[st::HP]) => vec![st::HP],
        Some(Row::Atk) if ok(i64::from(lim.atk_max), s[st::ATK1]) => {
            vec![st::ATK1, st::ATK2, st::ATK3]
        }
        Some(Row::HitMelee) if ok(i64::from(lim.hit_melee), s[st::HIT_MELEE]) => {
            vec![st::HIT_MELEE]
        }
        Some(Row::HitRanged) if ok(i64::from(lim.hit_ranged), s[st::HIT_RANGED]) => {
            vec![st::HIT_RANGED]
        }
        Some(Row::Aspd) if ok(i64::from(lim.aspd), s[st::ASPD]) => vec![st::ASPD],
        Some(Row::Def) if ok(i64::from(lim.def_add), s[st::DEF]) => vec![st::DEF],
        Some(Row::MDef) if ok(i64::from(lim.mdef_add), s[st::MDEF]) => vec![st::MDEF],
        Some(Row::AvoidMelee) if ok(i64::from(lim.avoid_melee), s[st::AVOID_MELEE]) => {
            vec![st::AVOID_MELEE]
        }
        Some(Row::AvoidRanged) if ok(i64::from(lim.avoid_ranged), s[st::AVOID_RANGED]) => {
            vec![st::AVOID_RANGED]
        }
        Some(Row::Matk) if ok(i64::from(lim.matk_max), s[st::MATK]) => vec![st::MATK],
        // intentional: magic hit is capped by `hit_ranged`
        Some(Row::HitMagic) if ok(i64::from(lim.hit_ranged), s[st::HIT_MAGIC]) => {
            vec![st::HIT_MAGIC]
        }
        Some(Row::Cspd) if ok(i64::from(lim.cspd), s[st::CSPD]) => vec![st::CSPD],
        Some(Row::MpRecover) if ok(i64::from(lim.mp), s[st::MP_RECOVER]) => vec![st::MP_RECOVER],
        Some(Row::Critical) if ok(i64::from(lim.cri), s[st::HIT_CRI]) => vec![st::HIT_CRI],
        Some(Row::AvoidCri) if ok(i64::from(lim.criavd), s[st::AVOID_CRI]) => vec![st::AVOID_CRI],
        Some(Row::AvoidMagic) if ok(i64::from(lim.avoid_magic), s[st::AVOID_MAGIC]) => vec![st::AVOID_MAGIC],
        // HP recovery is capped by `lim.hp`
        Some(Row::Recover) if ok(i64::from(lim.hp), s[st::HP_RECOVER]) => vec![st::HP_RECOVER],
        _ => Vec::new(),
    };
    for &i in &applied {
        s[i] = s[i].wrapping_add(1);
    }
    let slot = item.slot;
    if let (Some(r), false) = (row, applied.is_empty()) {
        grow = r;
        if let Some(Actor::Pet(p)) = w.resolve_mut(actor).map(|a| &mut a.actor) {
            let b = &mut p.base.base;
            let t = &mut b.status;
            match r {
                Row::Hp => b.max_hp = b.max_hp.wrapping_add(1),
                Row::Atk => {
                    for v in [
                        &mut t.min_atk1,
                        &mut t.max_atk1,
                        &mut t.min_atk2,
                        &mut t.max_atk2,
                        &mut t.min_atk3,
                        &mut t.max_atk3,
                    ] {
                        *v = v.wrapping_add(1);
                    }
                }
                Row::HitMelee => t.hit_melee = t.hit_melee.wrapping_add(1),
                Row::HitRanged => t.hit_ranged = t.hit_ranged.wrapping_add(1),
                Row::Aspd => t.aspd = t.aspd.wrapping_add(1),
                Row::Def => t.def_add = t.def_add.wrapping_add(1),
                Row::MDef => t.mdef_add = t.mdef_add.wrapping_add(1),
                Row::AvoidMelee => t.avoid_melee = t.avoid_melee.wrapping_add(1),
                Row::AvoidRanged => t.avoid_ranged = t.avoid_ranged.wrapping_add(1),
                Row::Matk => {
                    t.min_matk = t.min_matk.wrapping_add(1);
                    t.max_matk = t.max_matk.wrapping_add(1);
                }
                Row::HitMagic => t.hit_magic = t.hit_magic.wrapping_add(1),
                Row::Cspd => t.cspd = t.cspd.wrapping_add(1),
                Row::MpRecover => t.mp_recover_skill = t.mp_recover_skill.wrapping_add(1),
                Row::Critical => t.hit_critical = t.hit_critical.wrapping_add(1),
                Row::AvoidCri => t.avoid_critical = t.avoid_critical.wrapping_add(1),
                Row::AvoidMagic => t.avoid_magic = t.avoid_magic.wrapping_add(1),
                Row::Recover => t.hp_recover_skill = t.hp_recover_skill.wrapping_add(1),
            }
        }
    }
    // intentional: the item info and the pet grow packet (0x12C0, grow type HP) go out even when nothing grew
    if ride {
        super::pc_calc(w, owner, true);
    }
    crate::item::send_item_info(w, owner, slot, true);
    let Some(sid) = w.session_of(owner) else {
        return;
    };
    let owner_id = w.pc(owner).map_or(0, |p| p.actor_id.0);
    let shown = if ride { owner_id } else { pet_id };
    w.send(sid, pk::pet_grow(shown, owner_id, grow_type(grow)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_and_grow_types() {
        assert_eq!(table(false, PetGrowthReason::CriticalHit).len(), 0);
        assert_eq!(table(true, PetGrowthReason::PhysicalBeenHit).len(), 15);
        assert_eq!(grow_type(Row::Atk), 4);
        assert_eq!(
            pk::pet_grow(0x10, 0x20, grow_type(Row::Atk)),
            crate::testkit::hex("12 C0 00 00 00 10 00 00 00 20 00 00 00 04 00 00 00 01")
        );
    }
}
