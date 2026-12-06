//! Iris cards: gacha, assemble, open/insert/remove/lock, add slot and ability aggregation.

use lumeris_db::data::gd;
use lumeris_db::global::AbnormalStatus;
use lumeris_db::ids::ActorKey;
use lumeris_db::iris::{IrisDrawRate, ReleaseAbility};
use lumeris_db::item::{ContainerType, EquipSlot, Item, ItemType, SearchType};
use lumeris_lib::Packet;

use super::flags;
use crate::HResult;
use crate::ids::SessionId;
use crate::item;
use crate::packets::content as pk;
use crate::social::chat::send_system_text;
use crate::status_calc::calc_status;
use crate::world::World;

const LEVELS: [i32; 10] = [1, 30, 80, 150, 250, 370, 510, 660, 820, 999];
const ADD_SLOT_MATERIALS: [u32; 3] = [10073000, 10073100, 10073200];
const UNLOCK_ITEM: u32 = 16003400;
const ASSEMBLE_GOLD: i64 = 5000;

// ---- ability aggregation ----

/// `deck`: only the face card (the last one inserted).
fn cards_of(item: &Item, deck: bool) -> &[u32] {
    match item.cards.len() {
        n if deck && n > 0 => &item.cards[n - 1..],
        _ => &item.cards,
    }
}

fn level_of(v: i32) -> i32 {
    LEVELS.iter().take_while(|&&t| v >= t).count() as i32
}

/// Card vector values: per vector, in first-seen order; `lv` turns the sums into levels.
fn vector_values(cards: &[u32], lv: bool) -> Vec<(u32, i32)> {
    let mut out: Vec<(u32, i32)> = Vec::new();
    for c in cards.iter().filter_map(|id| gd().iris.cards.get(id)) {
        for &(v, n) in &c.abilities {
            match out.iter_mut().find(|x| x.0 == v) {
                Some(e) => e.1 = e.1.wrapping_add(n),
                None => out.push((v, n)),
            }
        }
    }
    if lv {
        out.iter_mut().for_each(|e| e.1 = level_of(e.1));
    }
    out
}

/// Release abilities of vector levels: summed per ability, in first-seen order.
fn release_abilities(levels: &[(u32, i32)]) -> Vec<(ReleaseAbility, i32)> {
    let mut out: Vec<(ReleaseAbility, i32)> = Vec::new();
    for (v, l) in levels {
        let Some(vec) = gd().iris.vectors.get(v) else { continue };
        for &(r, n) in vec.level(*l as u8) {
            match out.iter_mut().find(|x| x.0 == r) {
                Some(e) => e.1 = e.1.wrapping_add(n),
                None => out.push((r, n)),
            }
        }
    }
    out
}

/// Element sums of the cards.
fn iris_elements(cards: &[u32]) -> [i32; 7] {
    let mut e = [0i32; 7];
    for c in cards.iter().filter_map(|id| gd().iris.cards.get(id)) {
        for (a, b) in e.iter_mut().zip(c.elements.0) {
            *a = a.wrapping_add(b);
        }
    }
    e
}

fn elem16(e: [i32; 7]) -> [u16; 7] {
    e.map(|x| x as u16)
}

fn item_ability(item: &Item, deck: bool) -> pk::Ability {
    let cards = cards_of(item, deck);
    let vals = vector_values(cards, false);
    let lvs = vector_values(cards, true);
    let rel = release_abilities(&lvs);
    let slot0 = item.equip_slots(&gd().items.items).first().copied();
    let el = elem16(iris_elements(cards));
    pk::Ability {
        vectors: vals.iter().map(|x| x.0).collect(),
        vector_values: vals.iter().map(|x| x.1 as i16).collect(),
        vector_levels: lvs.iter().map(|x| x.1 as u8).collect(),
        release_abilities: rel.iter().map(|x| x.0 as i32).collect(),
        ability_values: rel.iter().map(|x| x.1).collect(),
        elements_attack: if slot0 == Some(EquipSlot::RightHand) { el } else { [0; 7] },
        elements_defence: if matches!(slot0, Some(EquipSlot::UpperBody | EquipSlot::ChestAcce)) { el } else { [0; 7] },
    }
}

/// Sends the card list of an item.
fn send_card_info(w: &mut World, sid: SessionId, item: &Item) {
    let cs = item.current_slot_or_base(&gd().items.items);
    w.send(sid, pk::item_iris_card_info(item.slot, cs, &item.cards));
}

/// Sends the card abilities: Deck, Max, then the character Total.
fn send_card_ability(w: &mut World, sid: SessionId, k: ActorKey, item: &Item) {
    w.send(sid, pk::iris_card_item_ability(pk::ABILITY_DECK, &item_ability(item, true)));
    w.send(sid, pk::iris_card_item_ability(pk::ABILITY_MAX, &item_ability(item, false)));
    let Ok(p) = w.pc(k) else { return };
    let levels: Vec<(u32, i32)> = p.iris_ability_levels.iter().map(|(a, b)| (*a, *b)).collect();
    let rel = release_abilities(&levels);
    let total = pk::Ability {
        vectors: p.iris_ability_values.keys().copied().collect(),
        vector_values: p.iris_ability_values.values().map(|v| *v as i16).collect(),
        vector_levels: p.iris_ability_levels.values().map(|v| *v as u8).collect(),
        release_abilities: rel.iter().map(|x| x.0 as i32).collect(),
        ability_values: rel.iter().map(|x| x.1).collect(),
        elements_attack: elem16(p.status.attackelements_iris.0),
        elements_defence: elem16(p.status.elements_iris.0),
    };
    w.send(sid, pk::iris_card_item_ability(pk::ABILITY_TOTAL, &total));
}

/// Adds the card vectors and elements of a locked equipped item to the PC (weapon: attack, armour: defence).
pub fn apply_card_abilities(w: &mut crate::world::World, pc: lumeris_db::ids::ActorKey, item: &lumeris_db::item::Item) {
    if !item.locked {
        return;
    }
    let vals = vector_values(&item.cards, false);
    let el = iris_elements(&item.cards);
    let ty = item.base_data(&gd().items.items).item_type;
    let Ok(p) = w.pc_mut(pc) else { return };
    for (v, n) in vals {
        let e = p.iris_ability_values.entry(v).or_insert(0);
        *e = e.wrapping_add(n);
    }
    let add = |to: &mut [i32; 7]| to.iter_mut().zip(el).for_each(|(a, b)| *a = a.wrapping_add(b));
    if ty.is_weapon() {
        add(&mut p.status.attackelements_iris.0);
    }
    if ty.is_armor() {
        add(&mut p.status.elements_iris.0);
    }
}

/// Applies the release abilities of the summed card vector levels to the status.
pub fn apply_res(w: &mut crate::world::World, pc: lumeris_db::ids::ActorKey) {
    let Ok(p) = w.pc_mut(pc) else { return };
    let levels: Vec<(u32, i32)> = p.iris_ability_values.iter().map(|(v, n)| (*v, level_of(*n))).collect();
    p.iris_ability_levels.extend(levels.iter().copied());
    for (r, value) in status_mod_ras(&levels, p.party_id.is_none()) {
        apply_release(p, r, value);
    }
}

/// Release abilities that apply to the status: vector ids < 1000 always, 1000..1100 only without a party, the
/// max per ability.
/// The party-composition vectors (1100..2000) are not applied: party members are not looked at here.
fn status_mod_ras(levels: &[(u32, i32)], solo: bool) -> Vec<(ReleaseAbility, i32)> {
    let mut ras: Vec<(ReleaseAbility, i32)> = Vec::new();
    for (v, l) in levels.iter().filter(|(v, _)| *v < 1000 || (solo && (1000..1100).contains(v))) {
        let Some(vec) = gd().iris.vectors.get(v) else { continue };
        for &(r, n) in vec.level(*l as u8) {
            match ras.iter_mut().find(|x| x.0 == r) {
                Some(e) => e.1 = e.1.max(n),
                None => ras.push((r, n)),
            }
        }
    }
    ras
}

/// Partner reliability bonus of the iris abilities against a mob race: additive percent.
pub fn partner_reliability_iris_bonus(p: &lumeris_db::actor::ActorPc, mob_race: lumeris_db::global::Race) -> i32 {
    use lumeris_db::global::Race;
    use ReleaseAbility as R;
    let levels: Vec<(u32, i32)> = p.iris_ability_levels.iter().map(|(a, b)| (*a, *b)).collect();
    let ras = status_mod_ras(&levels, p.party_id.is_none());
    let get = |r: R| ras.iter().find(|x| x.0 == r).map_or(0, |x| x.1);
    let race = match mob_race {
        Race::HUMAN => R::PART_RELIANCE_HUMAN,
        Race::BIRD => R::PART_RELIANCE_BIRD,
        Race::ANIMAL => R::PART_RELIANCE_ANIMAL,
        Race::INSECT => R::PART_RELIANCE_INSECT,
        Race::MAGIC_CREATURE => R::PART_RELIANCE_MAGIC_CREATURE,
        Race::PLANT => R::PART_RELIANCE_PLANT,
        Race::WATER_ANIMAL => R::PART_RELIANCE_WATER_ANIMAL,
        Race::MACHINE => R::PART_RELIANCE_MACHINE,
        Race::ROCK => R::PART_RELIANCE_ROCK,
        Race::ELEMENT => R::PART_RELIANCE_ELEMENT,
        Race::UNDEAD => R::PART_RELIANCE_UNDEAD,
        _ => return get(R::PART_RELIANCE_UP),
    };
    get(R::PART_RELIANCE_UP).wrapping_add(get(race))
}

/// One arm per release ability that changes the status; `value as i16` wraps.
fn apply_release(p: &mut lumeris_db::actor::ActorPc, r: ReleaseAbility, value: i32) {
    use AbnormalStatus as A;
    use ReleaseAbility as R;
    let v = value as i16;
    let s = &mut p.status;
    match r {
        R::STR_UP => { s.str_iris = s.str_iris.wrapping_add(v); }
        R::DEX_UP => { s.dex_iris = s.dex_iris.wrapping_add(v); }
        R::INT_UP => { s.int_iris = s.int_iris.wrapping_add(v); }
        R::VIT_UP => { s.vit_iris = s.vit_iris.wrapping_add(v); }
        R::AGI_UP => { s.agi_iris = s.agi_iris.wrapping_add(v); }
        R::MAG_UP => { s.mag_iris = s.mag_iris.wrapping_add(v); }
        R::HP_MAX_UP => { s.hp_iris = s.hp_iris.wrapping_add(v); }
        R::HP_PER_UP => { s.hp_rate_iris = s.hp_rate_iris.wrapping_add(v); }
        R::MP_MAX_UP => { s.mp_iris = s.mp_iris.wrapping_add(v); }
        R::MP_PER_UP => { s.mp_rate_iris = s.mp_rate_iris.wrapping_add(v); }
        R::SP_MAX_UP => { s.sp_iris = s.sp_iris.wrapping_add(v); }
        R::SP_PER_UP => { s.sp_rate_iris = s.sp_rate_iris.wrapping_add(v); }
        R::SKILL_SP_PER_DOWN => { s.sp_rate_down_iris = s.sp_rate_down_iris.wrapping_sub(v); }
        R::SKILL_MP_PER_DOWN => { s.mp_rate_down_iris = s.mp_rate_down_iris.wrapping_sub(v); }
        R::ATK_FIX_UP => { s.min_atk1_iris = s.min_atk1_iris.wrapping_add(v); s.min_atk2_iris = s.min_atk2_iris.wrapping_add(v); s.min_atk3_iris = s.min_atk3_iris.wrapping_add(v); s.max_atk1_iris = s.max_atk1_iris.wrapping_add(v); s.max_atk2_iris = s.max_atk2_iris.wrapping_add(v); s.max_atk3_iris = s.max_atk3_iris.wrapping_add(v); }
        R::ATK_PER_UP => { s.min_atk1_rate_iris = s.min_atk1_rate_iris.wrapping_add(v); s.min_atk2_rate_iris = s.min_atk2_rate_iris.wrapping_add(v); s.min_atk3_rate_iris = s.min_atk3_rate_iris.wrapping_add(v); s.max_atk1_rate_iris = s.max_atk1_rate_iris.wrapping_add(v); s.max_atk2_rate_iris = s.max_atk2_rate_iris.wrapping_add(v); s.max_atk3_rate_iris = s.max_atk3_rate_iris.wrapping_add(v); }
        R::MATK_FIX_UP => { s.min_matk_iris = s.min_matk_iris.wrapping_add(v); s.max_matk_iris = s.max_matk_iris.wrapping_add(v); }
        R::MATK_PER_UP => { s.min_matk_rate_iris = s.min_matk_rate_iris.wrapping_add(v); s.max_matk_rate_iris = s.max_matk_rate_iris.wrapping_add(v); }
        R::SHIT_FIX_UP => { s.hit_melee_iris = s.hit_melee_iris.wrapping_add(v); }
        R::SHIT_PER_UP => { s.hit_melee_rate_iris = s.hit_melee_rate_iris.wrapping_add(v); }
        R::LHIT_FIX_UP => { s.hit_ranged_iris = s.hit_ranged_iris.wrapping_add(v); }
        R::LHIT_PER_UP => { s.hit_ranged_rate_iris = s.hit_ranged_rate_iris.wrapping_add(v); }
        R::SAVOID_FIX_UP => { s.avoid_melee_iris = s.avoid_melee_iris.wrapping_add(v); }
        R::SAVOID_PER_UP => { s.avoid_melee_rate_iris = s.avoid_melee_rate_iris.wrapping_add(v); }
        R::LAVOID_FIX_UP => { s.avoid_ranged_iris = s.avoid_ranged_iris.wrapping_add(v); }
        R::LAVOID_PER_UP => { s.avoid_ranged_rate_iris = s.avoid_ranged_rate_iris.wrapping_add(v); }
        R::DEF_UP => { s.def_iris = s.def_iris.wrapping_add(v); }
        R::MDEF_FIX_UP => { s.mdef_iris = s.mdef_iris.wrapping_add(v); }
        R::WEAPON_FIX_UP => { s.weapon_add_iris = s.weapon_add_iris.wrapping_add(v); }
        R::WEAPON_PER_UP => { s.weapon_add_rate_iris = s.weapon_add_rate_iris.wrapping_add(v); }
        R::EQUIP_DEF_FIX_UP => { s.def_add_iris = s.def_add_iris.wrapping_add(v); }
        R::EQUIP_DEF_UP => { s.def_add_iris = s.def_add_iris.wrapping_add((i32::from(s.def_add_item).wrapping_mul(value / 100)) as i16); }
        R::AVOID_UP => { s.avoid_end_rate = s.avoid_end_rate.wrapping_add(v); }
        R::BDAMAGE_DOWN => { s.physical_rate_iris = s.physical_rate_iris.wrapping_sub(v); }
        R::MDAMAGE_DOWN => { s.magic_rate_iris = s.magic_rate_iris.wrapping_sub(v); }
        R::ELMDMG_PER_DWON => { s.element_down_iris = s.element_down_iris.wrapping_sub(v); }
        R::PT_DAMUP => { s.pt_dmg_up_iris = s.pt_dmg_up_iris.wrapping_sub(v); }
        R::PT_DAMDOWN => { s.pt_dmg_down_iris = s.pt_dmg_down_iris.wrapping_sub(v); }
        R::CRITICAL_UP => { s.hit_critical_iris = s.hit_critical_iris.wrapping_add(v); }
        R::CRIAVOID_UP => { s.avoid_critical_iris = s.avoid_critical_iris.wrapping_add(v); }
        R::GUARD_UP => { s.guard_iris = s.guard_iris.wrapping_add(v); }
        R::PAYLOAD_UP => { s.payl_iris = s.payl_iris.wrapping_add(v); }
        R::CAPACITY_UP => { s.volume_iris = s.volume_iris.wrapping_add(v); }
        R::PAYLOAD_FIX_UP => { s.payl_add_iris = s.payl_add_iris.wrapping_add(v); }
        R::CAPACITY_FIX_UP => { s.volume_add_iris = s.volume_add_iris.wrapping_add(v); }
        R::LV_DIFF_DOWN => { s.level_hit_iris = s.level_hit_iris.wrapping_add(v); }
        R::REGI_POISON_UP => { p.abnormal[A::Poison] = p.abnormal[A::Poison].wrapping_add(v); }
        R::REGI_STONE_UP => { p.abnormal[A::Stone] = p.abnormal[A::Stone].wrapping_add(v); }
        R::REGI_SLEEP_UP => { p.abnormal[A::Sleep] = p.abnormal[A::Sleep].wrapping_add(v); }
        R::REGI_SILENCE_UP => { p.abnormal[A::Silence] = p.abnormal[A::Silence].wrapping_add(v); }
        R::REGI_SLOW_UP => { p.abnormal[A::MoveSpeedDown] = p.abnormal[A::MoveSpeedDown].wrapping_add(v); }
        R::REGI_CONFUSION_UP => { p.abnormal[A::Confused] = p.abnormal[A::Confused].wrapping_add(v); }
        R::REGI_ICE_UP => { p.abnormal[A::Frozen] = p.abnormal[A::Frozen].wrapping_add(v); }
        R::REGI_STUN_UP => { p.abnormal[A::Stun] = p.abnormal[A::Stun].wrapping_add(v); }
        R::P_CSPD_PER_DOWN => { s.cspd_rate_iris = s.cspd_rate_iris.wrapping_sub(v); }
        R::P_CSPD_PER_UP => { s.cspd_rate_iris = s.cspd_rate_iris.wrapping_add(v); }
        R::M_CSPD_PER_DOWN => { s.cspd_rate_iris = s.cspd_rate_iris.wrapping_sub(v); }
        R::M_CSPD_PER_UP => { s.cspd_rate_iris = s.cspd_rate_iris.wrapping_add(v); }
        R::LV_DIFF_UP => { s.level_avoid_iris = s.level_avoid_iris.wrapping_add(v); }
        R::FOOD_UP => { s.foot_iris = s.foot_iris.wrapping_add(v); }
        R::POTION_UP => { s.potion_iris = s.potion_iris.wrapping_add(v); }
        R::DAMUP_HUMAN => { s.human_dmg_up_iris = s.human_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_BIRD => { s.bird_dmg_up_iris = s.bird_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_ANIMAL => { s.animal_dmg_up_iris = s.animal_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_INSECT => { s.insect_dmg_up_iris = s.insect_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_MAGIC_CREATURE => { s.magic_c_dmg_up_iris = s.magic_c_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_PLANT => { s.plant_dmg_up_iris = s.plant_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_WATER_ANIMAL => { s.water_a_dmg_up_iris = s.water_a_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_MACHINE => { s.machine_dmg_up_iris = s.machine_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_ROCK => { s.rock_dmg_up_iris = s.rock_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_ELEMENT => { s.element_dmg_up_iris = s.element_dmg_up_iris.wrapping_add(v); }
        R::DAMUP_UNDEAD => { s.undead_dmg_up_iris = s.undead_dmg_up_iris.wrapping_add(v); }
        R::DAMDOWN_HUMAN => { s.human_dmg_down_iris = s.human_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_BIRD => { s.bird_dmg_down_iris = s.bird_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_ANIMAL => { s.animal_dmg_down_iris = s.animal_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_INSECT => { s.insect_dmg_down_iris = s.insect_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_MAGIC_CREATURE => { s.magic_c_dmg_down_iris = s.magic_c_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_PLANT => { s.plant_dmg_down_iris = s.plant_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_WATER_ANIMAL => { s.water_a_dmg_down_iris = s.water_a_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_MACHINE => { s.machine_dmg_down_iris = s.machine_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_ROCK => { s.rock_dmg_down_iris = s.rock_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_ELEMENT => { s.element_dmg_down_iris = s.element_dmg_down_iris.wrapping_sub(v); }
        R::DAMDOWN_UNDEAD => { s.undead_dmg_down_iris = s.undead_dmg_down_iris.wrapping_sub(v); }
        R::HIT_HUMAN => { s.human_hit_up_iris = s.human_hit_up_iris.wrapping_add(v); }
        R::HIT_BIRD => { s.bird_hit_up_iris = s.bird_hit_up_iris.wrapping_add(v); }
        R::HIT_ANIMAL => { s.animal_hit_up_iris = s.animal_hit_up_iris.wrapping_add(v); }
        R::HIT_INSECT => { s.insect_hit_up_iris = s.insect_hit_up_iris.wrapping_add(v); }
        R::HIT_MAGIC_CREATURE => { s.magic_c_hit_up_iris = s.magic_c_hit_up_iris.wrapping_add(v); }
        R::HIT_PLANT => { s.plant_hit_up_iris = s.plant_hit_up_iris.wrapping_add(v); }
        R::HIT_WATER_ANIMAL => { s.water_a_hit_up_iris = s.water_a_hit_up_iris.wrapping_add(v); }
        R::HIT_MACHINE => { s.machine_hit_up_iris = s.machine_hit_up_iris.wrapping_add(v); }
        R::HIT_ROCK => { s.rock_hit_up_iris = s.rock_hit_up_iris.wrapping_add(v); }
        R::HIT_ELEMENT => { s.element_hit_up_iris = s.element_hit_up_iris.wrapping_add(v); }
        R::HIT_UNDEAD => { s.undead_hit_up_iris = s.undead_hit_up_iris.wrapping_add(v); }
        R::AVOID_HUMAN => { s.human_avoid_up_iris = s.human_avoid_up_iris.wrapping_add(v); }
        R::AVOID_BIRD => { s.bird_avoid_up_iris = s.bird_avoid_up_iris.wrapping_add(v); }
        R::AVOID_ANIMAL => { s.animal_avoid_up_iris = s.animal_avoid_up_iris.wrapping_add(v); }
        R::AVOID_INSECT => { s.insect_avoid_up_iris = s.insect_avoid_up_iris.wrapping_add(v); }
        R::AVOID_MAGIC_CREATURE => { s.magic_c_avoid_up_iris = s.magic_c_avoid_up_iris.wrapping_add(v); }
        R::AVOID_PLANT => { s.plant_avoid_up_iris = s.plant_avoid_up_iris.wrapping_add(v); }
        R::AVOID_WATER_ANIMAL => { s.water_a_avoid_up_iris = s.water_a_avoid_up_iris.wrapping_add(v); }
        R::AVOID_MACHINE => { s.machine_avoid_up_iris = s.machine_avoid_up_iris.wrapping_add(v); }
        R::AVOID_ROCK => { s.rock_avoid_up_iris = s.rock_avoid_up_iris.wrapping_add(v); }
        R::AVOID_ELEMENT => { s.element_avoid_up_iris = s.element_avoid_up_iris.wrapping_add(v); }
        R::AVOID_UNDEAD => { s.undead_avoid_up_iris = s.undead_avoid_up_iris.wrapping_add(v); }
        R::CRITICAL_HUMAN => { s.human_cri_up_iris = s.human_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_BIRD => { s.bird_cri_up_iris = s.bird_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_ANIMAL => { s.animal_cri_up_iris = s.animal_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_INSECT => { s.insect_cri_up_iris = s.insect_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_MAGIC_CREATURE => { s.magic_c_cri_up_iris = s.magic_c_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_PLANT => { s.plant_cri_up_iris = s.plant_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_WATER_ANIMAL => { s.water_a_cri_up_iris = s.water_a_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_MACHINE => { s.machine_cri_up_iris = s.machine_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_ROCK => { s.rock_cri_up_iris = s.rock_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_ELEMENT => { s.element_cri_up_iris = s.element_cri_up_iris.wrapping_add(v); }
        R::CRITICAL_UNDEAD => { s.undead_cri_up_iris = s.undead_cri_up_iris.wrapping_add(v); }
        // PART_R_HPMAX_FIX_UP / PART_R_HPMAX_UP raise the partner/pet MaxHP and are not applied to the PC.
        _ => {}
    }
}

// ---- client handlers ----

/// Handles the add-slot confirm (0x13E3): drills one more card slot into an item.
pub fn on_iris_add_slot_confirm(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (slot, material, support, protect) = (p.get_u32_at(2)?, p.get_u32_at(6)?, p.get_u32_at(10)?, p.get_u32_at(14)?);
    // security: no item change during a player trade (see `open_item`)
    if !flags(w, sid).is_some_and(|f| f.iris_add_slot) || crate::social::trade::is_trading(w, sid) {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    let fail = |w: &mut World, r: u8| {
        w.send(sid, pk::iris_add_slot_result(r));
        if let Some(f) = flags(w, sid) {
            f.iris_add_slot = false;
        }
    };
    let t = &gd().items.items;
    // security: only an item the add-slot list offers can be drilled (no materials, non-equipment or other
    // equip slots)
    let Some(it) = w.pc(k)?.inventory.get_item(slot).filter(|_| add_slot_targets(w, k).contains(&slot)).cloned() else {
        fail(w, pk::ADD_SLOT_NO_ITEM);
        return Ok(());
    };
    // security: only the three crystals are materials.
    if !ADD_SLOT_MATERIALS.contains(&material) || item::count_item(w, k, material) == 0 {
        fail(w, pk::ADD_SLOT_NO_RIGHT_MATERIAL);
        return Ok(());
    }
    let gold = i64::from(it.base_data(t).possible_lv) * 1000;
    if w.pc(k)?.gold() <= gold {
        fail(w, pk::ADD_SLOT_NOT_ENOUGH_GOLD);
        return Ok(());
    }
    let chest = it.equip_slots(t).contains(&EquipSlot::ChestAcce);
    let cs = i32::from(it.current_slot_or_base(t));
    if cs >= if chest { 5 } else { 10 } {
        fail(w, pk::ADD_SLOT_FAILED);
        return Ok(());
    }
    let pc = w.pc_mut(k)?;
    pc.set_gold(pc.gold() - gold);
    item::delete_item_id(w, k, material, 1, true);
    let mut rate = if chest { 100 - cs * 20 } else { 100 - cs * 10 };
    if rate < 0 {
        rate = 5;
    }
    const DRILLS: [(u32, i32, i32); 9] = [
        (16001406, 2, 100),
        (16001400, 3, 5),
        (16001401, 4, 5),
        (16001402, 5, 5),
        (16001403, 6, 5),
        (16001404, 7, 5),
        (16001405, 8, 5),
        (16001407, 9, 5),
        (16001408, 10, 5),
    ];
    // security: a drill counts only when the player owns one.
    if let Some(&(id, _, add)) = DRILLS.iter().find(|&&(id, below, _)| id == support && cs < below)
        && item::count_item(w, k, id) > 0
    {
        item::delete_item_id(w, k, id, 1, true);
        rate += add;
    }
    // security: only the slot insurance book protects
    let protected = protect == SLOT_INSURANCE && item::count_item(w, k, protect) > 0;
    if protected {
        item::delete_item_id(w, k, protect, 1, true);
    }
    if w.rnd(1, 100) < rate {
        w.send(sid, pk::iris_add_slot_result(pk::ADD_SLOT_OK));
        crate::world::broadcast::send_effect(w, k, 5145);
        if let Some(i) = w.pc_mut(k)?.inventory.get_item_mut(slot) {
            i.current_slot = (cs + 1) as u8;
        }
        item::send_item_info(w, k, slot, true);
        send_add_slot_list(w, sid, k);
    } else if protected {
        send_system_text(w, sid, "Equipment slot drilling failed! Used a protection scroll (drilling).");
        w.send(sid, pk::iris_add_slot_result(pk::ADD_SLOT_FAILED));
        send_add_slot_list(w, sid, k);
    } else {
        item::delete_item(w, k, slot, 1, true);
        fail(w, pk::ADD_SLOT_FAILED);
    }
    Ok(())
}

/// The equipment the add-slot window may drill: weapon, body and chest accessory items in the bags and worn,
/// below their slot cap (10, 5 for a chest accessory).
fn add_slot_targets(w: &World, k: ActorKey) -> Vec<u32> {
    let t = &gd().items.items;
    let Ok(pc) = w.pc(k) else { return Vec::new() };
    let inv = &pc.inventory;
    let mut out = Vec::new();
    for c in [ContainerType::Body, ContainerType::BackBag, ContainerType::LeftBag, ContainerType::RightBag] {
        for i in inv.get_container(c) {
            let base = i.base_data(t);
            let slots = base.equip_slots();
            let cs = i.current_slot_or_base(t);
            // security: a transformed item (`change_mode`) cannot be drilled (its failure delete is refused, so a
            // failed drill would cost nothing)
            if !base.item_type.is_equipment() || i.change_mode || cs >= 10 || (slots.contains(&EquipSlot::ChestAcce) && cs >= 5) {
                continue;
            }
            if matches!(slots.first(), Some(EquipSlot::ChestAcce | EquipSlot::UpperBody | EquipSlot::RightHand)) {
                out.push(i.slot);
            }
        }
    }
    for (s, max) in [(EquipSlot::RightHand, 10), (EquipSlot::UpperBody, 10), (EquipSlot::ChestAcce, 5)] {
        if let Some(i) = inv.equipment(s).filter(|i| i.current_slot_or_base(t) < max) {
            out.push(i.slot);
        }
    }
    out
}

/// The add-slot list: owned materials first, then the eligible equipment, then owned drills and the insurance book.
pub fn add_slot_list(w: &World, k: ActorKey) -> Vec<u32> {
    let Ok(pc) = w.pc(k) else { return Vec::new() };
    let inv = &pc.inventory;
    let mut out = add_slot_targets(w, k);
    let first = |id: u32| (item::count_item(w, k, id) > 0).then(|| inv.get_item_by(id, SearchType::ItemId)).flatten();
    for id in ADD_SLOT_MATERIALS {
        if let Some(i) = first(id) {
            out.insert(0, i.slot);
        }
    }
    // each drill is counted and listed by the same id.
    for id in [16001400, 16001401, 16001402, 16001403, 16001404, 16001405, 16001407, 16001408, 16001500, 16001406] {
        if let Some(i) = first(id) {
            out.push(i.slot);
        }
    }
    out
}

fn send_add_slot_list(w: &mut World, sid: SessionId, k: ActorKey) {
    let l = add_slot_list(w, k);
    w.send(sid, pk::iris_add_slot_item_list(&l));
}

/// Handles the add-slot cancel (0x13E5).
pub fn on_iris_add_slot_cancel(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(f) = flags(w, sid) {
        f.iris_add_slot = false;
    }
    Ok(())
}

/// The slot protection item the add-slot list offers.
const SLOT_INSURANCE: u32 = 16001500;

/// The support item ids the assemble window offers.
const ASSEMBLE_SUPPORT: [u32; 6] = [16003700, 16003701, 16003702, 16003703, 10087100, 10087101];
const ASSEMBLE_PROTECT: u32 = 16003600;

/// security: the support and protect items count only when owned, only the ids the window offers count, and
/// neither may be the card being assembled.
pub fn assemble_extras(card_id: u32, support: u32, protect: u32, count: impl Fn(u32) -> u32) -> (Option<u32>, Option<u32>) {
    let support = (ASSEMBLE_SUPPORT.contains(&support) && support != card_id && count(support) > 0).then_some(support);
    let protect = (protect == ASSEMBLE_PROTECT && protect != card_id && count(protect) > 0).then_some(protect);
    (support, protect)
}

/// Handles the card assemble confirm (0x140B): merges cards of one rank into the next card.
pub fn on_iris_card_assemble(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (card_id, support, protect) = (p.get_u32_at(2)?, p.get_u32_at(6)?, p.get_u32_at(10)?);
    // the confirm is ignored outside the assemble window.
    if !flags(w, sid).is_some_and(|f| f.iris_card_assemble) {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    let result = |w: &mut World, r: u8| {
        w.send(sid, pk::iris_card_assemble_result(r));
        if r != pk::ASSEMBLE_OK
            && let Some(f) = flags(w, sid)
        {
            f.iris_card_assemble = false;
        }
    };
    let owned = item::count_item(w, k, card_id);
    if owned == 0 {
        result(w, pk::ASSEMBLE_NO_ITEM);
        return Ok(());
    }
    let Some(card) = gd().iris.cards.get(&card_id) else { return Ok(()) };
    if card.next_card == 0 {
        result(w, pk::ASSEMBLE_SUCCESS_NOT_ENOUGH_ITEM);
        return Ok(());
    }
    // a card rank outside 0..=3 is ignored (nothing has changed yet).
    let Some((mut rate, need)) = usize::try_from(card.rank).ok().and_then(|r| Some(([90, 60, 30, 5].get(r)?, [10u32, 2, 2, 2].get(r)?))).map(|(a, b)| (*a, *b)) else {
        return Ok(());
    };
    let (support, protect) = assemble_extras(card_id, support, protect, |id| item::count_item(w, k, id));
    match support {
        Some(10087101 | 10087100) => rate += 100,
        Some(_) => rate += 5,
        None => {}
    }
    if owned < need {
        result(w, pk::ASSEMBLE_SUCCESS_NOT_ENOUGH_ITEM);
        return Ok(());
    }
    let pc = w.pc_mut(k)?;
    if pc.gold() < ASSEMBLE_GOLD {
        result(w, pk::ASSEMBLE_NOT_ENOUGH_GOLD);
        return Ok(());
    }
    pc.set_gold(pc.gold() - ASSEMBLE_GOLD);
    for id in [support, protect].into_iter().flatten() {
        item::delete_item_id(w, k, id, 1, true);
    }
    if w.rnd(0, 99) < rate {
        item::delete_item_id(w, k, card_id, need as u16, true);
        item::add_item(w, k, gd().items.items.new_item(card.next_card, true), true, false);
        result(w, pk::ASSEMBLE_OK);
    } else {
        if protect.is_none() {
            item::delete_item_id(w, k, card_id, need as u16, true);
        }
        result(w, pk::ASSEMBLE_FAILED);
    }
    Ok(())
}

/// Handles the card assemble cancel (0x140D).
pub fn on_iris_card_assemble_cancel(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(f) = flags(w, sid) {
        f.iris_card_assemble = false;
    }
    Ok(())
}

const OPEN_OK: i32 = 0;
const OPEN_NO_ITEM: i32 = -1;
const OPEN_NO_SLOT: i32 = -3;
const INSERT_OK: i32 = 0;
const INSERT_CANNOT_SET: i32 = -2;
const INSERT_SLOT_OVER: i32 = -3;
const REMOVE_OK: i32 = 0;
const REMOVE_FAILED: i32 = -2;

/// Handles the card window open (0x1DB0) for an item with card slots.
pub fn on_iris_card_open(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(2)?;
    let k = w.session_pc(sid)?;
    // security: a stack-0 equipment dummy carries a copy of the worn item's cards; opening it would let them be taken
    // out as new cards
    let Some(it) = w.pc(k)?.inventory.get_item(slot).filter(|i| i.stack > 0).cloned() else {
        w.send(sid, pk::iris_card_open_result(OPEN_NO_ITEM));
        return Ok(());
    };
    if it.current_slot_or_base(&gd().items.items) == 0 {
        w.send(sid, pk::iris_card_open_result(OPEN_NO_SLOT));
        return Ok(());
    }
    if let Some(f) = flags(w, sid) {
        f.iris_card_item = it.slot;
    }
    w.send(sid, pk::iris_card_open_result(OPEN_OK));
    send_card_ability(w, sid, k, &it);
    Ok(())
}

/// Handles the card window close (0x1DB2).
pub fn on_iris_card_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(f) = flags(w, sid) {
        f.iris_card_item = 0;
    }
    Ok(())
}

/// The open card item's slot (`iris_card_item`) and a copy of its item. security: none during a player trade, so
/// no card can be taken out of an item already offered there (both sides confirmed) to hand over a bare item.
fn open_item(w: &mut World, sid: SessionId) -> Option<(ActorKey, u32, Item)> {
    if crate::social::trade::is_trading(w, sid) {
        return None;
    }
    let slot = flags(w, sid)?.iris_card_item;
    let k = w.session_pc(sid).ok()?;
    let it = w.pc(k).ok()?.inventory.get_item(slot).filter(|i| i.stack > 0).cloned()?;
    Some((k, slot, it))
}

/// Handles the card insert (0x1DB6).
pub fn on_iris_card_insert(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let card_slot = p.get_u32_at(2)?;
    let Some((k, slot, it)) = open_item(w, sid) else { return Ok(()) };
    let t = &gd().items.items;
    if it.cards.len() >= usize::from(it.current_slot_or_base(t)) {
        w.send(sid, pk::iris_card_insert_result(INSERT_SLOT_OVER));
        return Ok(());
    }
    // security: the card cannot be the target item itself.
    let Some(card) = w.pc(k)?.inventory.get_item(card_slot).filter(|c| c.slot != slot).cloned() else { return Ok(()) };
    if card.base_data(t).item_type != ItemType::IRIS_CARD {
        return Ok(());
    }
    if !gd().iris.cards.contains_key(&card.id) {
        w.send(sid, pk::iris_card_insert_result(INSERT_CANNOT_SET));
        return Ok(());
    }
    item::delete_item(w, k, card.slot, 1, true);
    w.send(sid, pk::iris_card_insert_result(INSERT_OK));
    let Some(target) = w.pc_mut(k)?.inventory.get_item_mut(slot) else { return Ok(()) };
    target.cards.push(card.id);
    let target = target.clone();
    send_card_info(w, sid, &target);
    send_card_ability(w, sid, k, &target);
    calc_status(w, k);
    Ok(())
}

/// Handles the card remove (0x1DBB).
pub fn on_iris_card_remove(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let idx = p.get_i16_at(2)?;
    // a negative or out-of-range card index answers FAILED.
    let found = open_item(w, sid).filter(|(_, _, it)| !it.locked && idx >= 0 && (idx as usize) < it.cards.len());
    let Some((k, slot, _)) = found else {
        w.send(sid, pk::iris_card_remove_result(REMOVE_FAILED));
        return Ok(());
    };
    w.send(sid, pk::iris_card_remove_result(REMOVE_OK));
    let Some(target) = w.pc_mut(k)?.inventory.get_item_mut(slot) else { return Ok(()) };
    let id = target.cards.remove(idx as usize);
    let target = target.clone();
    item::add_item(w, k, gd().items.items.new_item(id, true), true, false);
    send_card_info(w, sid, &target);
    send_card_ability(w, sid, k, &target);
    Ok(())
}

/// Handles the card lock (0x1DC9).
pub fn on_iris_card_lock(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let Some((k, slot, _)) = open_item(w, sid) else { return Ok(()) };
    if let Some(i) = w.pc_mut(k)?.inventory.get_item_mut(slot) {
        i.locked = true;
    }
    item::send_item_identify(w, k, slot);
    w.send(sid, pk::iris_card_lock_result());
    Ok(())
}

/// Handles the card unlock (0x1DCB).
pub fn on_iris_card_unlock(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let Some((k, slot, _)) = open_item(w, sid) else { return Ok(()) };
    // without item 16003400 the item stays locked.
    if item::count_item(w, k, UNLOCK_ITEM) == 0 {
        w.send(sid, pk::iris_card_unlock_result(1));
        return Ok(());
    }
    if let Some(i) = w.pc_mut(k)?.inventory.get_item_mut(slot) {
        i.locked = false;
    }
    item::send_item_identify(w, k, slot);
    item::delete_item_id(w, k, UNLOCK_ITEM, 1, true);
    w.send(sid, pk::iris_card_unlock_result(0));
    Ok(())
}

/// Gacha draw type, by draw item id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawType {
    Random,
    Only(i32),
    AtLeastOneSuperRare,
}

pub fn draw_type(item_id: u32) -> DrawType {
    match item_id {
        10067301 => DrawType::Only(1),
        10067302 => DrawType::Only(2),
        10067303 => DrawType::Only(3),
        10067304 => DrawType::Only(4),
        16003311 => DrawType::AtLeastOneSuperRare,
        _ => DrawType::Random,
    }
}

/// The gacha draw. `page` = (card id, rarity) of the page's cards in table order; `rng(a, b)` is inclusive on
/// both ends (`World::rnd`). `None` when the page has no drawable card (the rarity fallback would never end).
pub fn draw(
    page: &[(u32, i32)],
    count: u32,
    ty: DrawType,
    rates: Option<&IrisDrawRate>,
    rng: &mut dyn FnMut(i32, i32) -> i32,
) -> Option<Vec<u32>> {
    if !page.iter().any(|c| (1..=4).contains(&c.1)) {
        return None;
    }
    let (sr, r, uc) = rates.map_or((5, 55, 185), |d| (d.super_rarity_rate, d.rarity_rate, d.uncommon_rate));
    let of = |rank: i32| page.iter().filter(move |c| c.1 == rank).map(|c| c.0).collect::<Vec<u32>>();
    // `rng(0, n - 1)` is inclusive: every card can be picked
    let pick = |l: &[u32], rng: &mut dyn FnMut(i32, i32) -> i32| {
        if l.len() == 1 { l[0] } else { l[rng(0, l.len() as i32 - 1).max(0) as usize] }
    };
    let mut out: Vec<(u32, i32)> = Vec::new();
    for _ in 0..count {
        let lottery = rng(0, 1000);
        let mut rank = if lottery < sr {
            4
        } else if lottery < r {
            3
        } else if lottery < uc {
            2
        } else {
            1
        };
        while of(rank).is_empty() {
            rank = if rank - 1 > 0 { rank - 1 } else { 4 };
        }
        out.push((pick(&of(rank), rng), rank));
    }
    match ty {
        DrawType::Random => {}
        // a page without that rarity keeps the drawn cards.
        DrawType::Only(want) if !of(want).is_empty() => {
            let pool = of(want);
            let (keep, swap): (Vec<_>, Vec<_>) = out.into_iter().partition(|c| c.1 == want);
            out = keep;
            for _ in swap {
                let i = rng(0, pool.len() as i32 - 1).max(0) as usize;
                out.push((pool[i], want));
            }
        }
        DrawType::Only(_) => {}
        DrawType::AtLeastOneSuperRare => {
            let pool = of(4);
            if !out.is_empty() && !pool.is_empty() && !out.iter().any(|c| c.1 == 4) {
                let i = rng(0, out.len() as i32 - 1).max(0) as usize;
                out.remove(i);
                let j = rng(0, pool.len() as i32 - 1).max(0) as usize;
                out.push((pool[j], 4));
            }
        }
    }
    Some(out.into_iter().map(|c| c.0).collect())
}

/// Handles the gacha draw (0x1DD9).
pub fn on_iris_gacha(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let key = (p.get_u32_at(2)?, p.get_u32_at(6)?, p.get_u32_at(10)?);
    // the draw is ignored outside the gacha window.
    if !flags(w, sid).is_some_and(|f| f.iris_gacha) {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    let item_id = key.2;
    if item::count_item(w, k, item_id) == 0 {
        return Ok(());
    }
    let Some(g) = gd().iris.gacha.get(&key) else { return Ok(()) };
    let page: Vec<(u32, i32)> = gd().iris.cards.iter().filter(|c| c.page == g.page_id).map(|c| (c.id, c.rarity)).collect();
    let rates = gd().iris.draw_rates.get(&key);
    let mut rng = |a, b| w.rnd(a, b);
    let Some(ids) = draw(&page, g.count, draw_type(item_id), rates, &mut rng) else { return Ok(()) };
    item::delete_item_id(w, k, item_id, 1, true);
    for &id in &ids {
        let mut it = gd().items.items.new_item(id, true);
        it.stack = 1;
        item::add_item(w, k, it, true, false);
    }
    w.send(sid, pk::iris_gacha_result(&ids));
    Ok(())
}

/// Handles the gacha cancel (0x1DDB).
pub fn on_iris_gacha_cancel(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(f) = flags(w, sid) {
        f.iris_gacha = false;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assemble_extras_whitelist() {
        let count = |_| 5;
        assert_eq!(assemble_extras(1, 16003700, 16003600, count), (Some(16003700), Some(16003600)));
        assert_eq!(assemble_extras(1, 10087101, 0, count), (Some(10087101), None));
        // junk items and swapped roles count for nothing
        assert_eq!(assemble_extras(1, 10000000, 10000001, count), (None, None));
        assert_eq!(assemble_extras(1, 16003600, 16003700, count), (None, None));
        assert_eq!(assemble_extras(1, 16003700, 16003600, |_| 0), (None, None));
    }

    #[test]
    fn levels() {
        assert_eq!([0, 1, 29, 30, 999, 5000].map(level_of), [0, 1, 1, 2, 10, 10]);
    }

    #[test]
    fn at_least_one_sr_and_last_reachable() {
        let page: Vec<(u32, i32)> = (0..6).map(|i| (100 + i, 1)).chain([(200, 4), (201, 4)]).collect();
        let mut w = World::new();
        let mut seen = Vec::new();
        for _ in 0..200 {
            let d = draw(&page, 10, DrawType::AtLeastOneSuperRare, None, &mut |a, b| w.rnd(a, b)).unwrap_or_default();
            assert_eq!(d.len(), 10);
            assert!(d.iter().any(|id| *id >= 200));
            seen.extend(d);
        }
        // `rnd(0, n - 1)` is inclusive, so the last card of a rank is drawn too
        assert!(seen.contains(&105) && seen.contains(&201));
        assert_eq!(draw(&[(1, 5)], 3, DrawType::Random, None, &mut |a, _| a), None);
        assert_eq!(draw(&page, 2, DrawType::Only(3), None, &mut |a, _| a), Some(vec![200, 200]));
    }
}
