//! Per-actor combat stat scratchpad. Never persisted.
//! The shared enums (`Element`, `AbnormalStatus`, `AttackType`) live in `global.rs`.

use std::any::Any;
use std::collections::HashMap;
use std::time::Instant;

use crate::actor::SlotDict;
use crate::global::{AttackType, ElementArray};
use crate::ids::ActorKey;

/// A status addition object. `Sync` on top of `Any + Send + Debug` so that `GameData` (fictitious actors) stays
/// `Sync`.
pub trait AdditionObj: Any + Send + Sync + std::fmt::Debug {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// The status additions by name, in slot order: a removed entry frees its slot and the next new key reuses it, so
/// `keys()` snapshots iterate in slot order, which differs from insertion order once an entry was removed.
#[derive(Debug, Default)]
pub struct AdditionMap(SlotDict<String, Box<dyn AdditionObj>>);

/// A shadow copies `Status` but not its additions, so a clone starts empty.
impl Clone for AdditionMap {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl AdditionMap {
    pub fn contains_key(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    pub fn get(&self, name: &str) -> Option<&dyn AdditionObj> {
        self.0.get(name).map(|a| a.as_ref())
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut dyn AdditionObj> {
        match self.0.get_mut(name) {
            Some(a) => Some(a.as_mut()),
            None => None,
        }
    }

    /// Sets `name` to `a`: an existing key keeps its slot, a new one takes the last freed slot; returns the old one.
    pub fn insert(&mut self, name: String, a: Box<dyn AdditionObj>) -> Option<Box<dyn AdditionObj>> {
        self.0.insert(name, a)
    }

    pub fn remove(&mut self, name: &str) -> Option<Box<dyn AdditionObj>> {
        self.0.remove(name)
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Selects one of the six `*_chip` fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stat {
    Str,
    Dex,
    Int,
    Vit,
    Agi,
    Mag,
}

macro_rules! status_fields {
    ($($(#[$m:meta])* $name:ident: $ty:ty = $default:expr $(=> $reset:expr)?,)*) => {
        /// Combat stats of one actor: base values, item/iris/chip/card bonuses, skill bonuses and the active
        /// additions. `*_tamaire` and `*_tit` are never written, so they stay 0.
        #[derive(Debug, Clone)]
        pub struct Status {
            $($(#[$m])* pub $name: $ty,)*
        }

        /// The starting value of every field; element maps pre-filled with 0.
        impl Default for Status {
            fn default() -> Self {
                Self { $($name: $default,)* }
            }
        }

        impl Status {
            /// Resets the item, iris, chip and Ygg-card bonuses to the values marked `=>` in the table, including
            /// the per-race avoid iris multipliers (to 100) and critical iris bonuses (to 0).
            pub fn clear_item(&mut self) {
                $($(self.$name = $reset;)?)*
            }
        }

        #[cfg(test)]
        const CLEAR_ITEM_FIELDS: &[&str] = &[$($([stringify!($name), stringify!($reset)][0],)?)*];
    };
}

// `name: type = default => clear_item value`.
status_fields! {
    hate_rate: f32 = 1.0,
    damage_rate: f32 = 1.0,
    plant_shield: u32 = 0,
    def_ratio_atk: bool = false,
    min_atk_bs: u16 = 0,
    max_atk_bs: u16 = 0,
    min_matk_bs: u16 = 0,
    max_matk_bs: u16 = 0,
    def_bs: u16 = 0,
    mdef_bs: u16 = 0,
    def_add_bs: i16 = 0,
    mdef_add_bs: i16 = 0,
    hit_melee_bs: u16 = 0,
    hit_ranged_bs: u16 = 0,
    hit_magic_bs: u16 = 0,
    hit_critical_bs: u16 = 0,
    avoid_melee_bs: u16 = 0,
    avoid_ranged_bs: u16 = 0,
    avoid_magic_bs: u16 = 0,
    avoid_critical_bs: u16 = 0,
    aspd_bs: i16 = 0,
    cspd_bs: i16 = 0,
    hp_recover_bs: i16 = 0,
    mp_recover_bs: i16 = 0,
    sp_recover_bs: i16 = 0,
    str_rev: u16 = 0,
    dex_rev: u16 = 0,
    int_rev: u16 = 0,
    vit_rev: u16 = 0,
    agi_rev: u16 = 0,
    mag_rev: u16 = 0,
    min_atk1: u16 = 0,
    min_atk2: u16 = 0,
    min_atk3: u16 = 0,
    max_atk1: u16 = 0,
    max_atk2: u16 = 0,
    max_atk3: u16 = 0,
    min_matk: u16 = 0,
    max_matk: u16 = 0,
    def: u16 = 0,
    mdef: u16 = 0,
    def_add: i16 = 0,
    mdef_add: i16 = 0,
    hit_melee: u16 = 0,
    hit_ranged: u16 = 0,
    hit_magic: u16 = 0,
    hit_critical: u16 = 0,
    avoid_melee: u16 = 0,
    avoid_ranged: u16 = 0,
    avoid_magic: u16 = 0,
    avoid_critical: u16 = 0,
    aspd: i16 = 0,
    cspd: i16 = 0,
    hp_recover: i16 = 0,
    mp_recover: i16 = 0,
    sp_recover: i16 = 0,
    hp_medicine: i16 = 0,
    mp_medicine: i16 = 0,
    sp_medicine: i16 = 0,
    atk1_item: i16 = 0 => 0,
    atk2_item: i16 = 0 => 0,
    atk3_item: i16 = 0 => 0,
    matk_item: i16 = 0 => 0,
    atk1_rate_item: i16 = 100 => 100,
    atk2_rate_item: i16 = 100 => 100,
    atk3_rate_item: i16 = 100 => 100,
    matk_rate_item: i16 = 100 => 100,
    def_item: i16 = 0 => 0,
    mdef_item: i16 = 0 => 0,
    def_add_item: i16 = 0 => 0,
    mdef_add_item: i16 = 0 => 0,
    guard_item: i16 = 0 => 0,
    hit_melee_item: i16 = 0 => 0,
    hit_ranged_item: i16 = 0 => 0,
    hit_magic_item: i16 = 0 => 0,
    hit_critical_item: i16 = 0 => 0,
    avoid_melee_item: i16 = 0 => 0,
    avoid_ranged_item: i16 = 0 => 0,
    avoid_magic_item: i16 = 0 => 0,
    avoid_critical_item: i16 = 0 => 0,
    aspd_item: i16 = 0 => 0,
    cspd_item: i16 = 0 => 0,
    str_item: i16 = 0 => 0,
    dex_item: i16 = 0 => 0,
    int_item: i16 = 0 => 0,
    vit_item: i16 = 0 => 0,
    agi_item: i16 = 0 => 0,
    mag_item: i16 = 0 => 0,
    hp_item: i32 = 0 => 0,
    sp_item: i32 = 0 => 0,
    mp_item: i32 = 0 => 0,
    payl_item: i32 = 0 => 0,
    hp_rate_item: i32 = 100 => 100,
    sp_rate_item: i32 = 100 => 100,
    mp_rate_item: i32 = 100 => 100,
    hp_recover_item: i16 = 0 => 0,
    sp_recover_item: i16 = 0 => 0,
    mp_recover_item: i16 = 0 => 0,
    cri_item: i16 = 0 => 0,
    criavd_item: i16 = 0 => 0,
    speed_item: i32 = 0 => 0,
    weapon_add_iris: i16 = 0 => 0,
    weapon_add_rate_iris: i16 = 0 => 0,
    level_hit_iris: i16 = 0 => 0,
    level_avoid_iris: i16 = 0 => 0,
    avoid_end_rate: i16 = 100 => 100,
    physical_rate_iris: i16 = 100 => 100,
    magic_rate_iris: i16 = 100 => 100,
    element_down_iris: i16 = 100 => 100,
    foot_iris: i16 = 100 => 100,
    potion_iris: i16 = 100 => 100,
    human_dmg_up_iris: i16 = 100 => 100,
    bird_dmg_up_iris: i16 = 100 => 100,
    animal_dmg_up_iris: i16 = 100 => 100,
    insect_dmg_up_iris: i16 = 100 => 100,
    magic_c_dmg_up_iris: i16 = 100 => 100,
    plant_dmg_up_iris: i16 = 100 => 100,
    water_a_dmg_up_iris: i16 = 100 => 100,
    machine_dmg_up_iris: i16 = 100 => 100,
    rock_dmg_up_iris: i16 = 100 => 100,
    element_dmg_up_iris: i16 = 100 => 100,
    undead_dmg_up_iris: i16 = 100 => 100,
    human_dmg_down_iris: i16 = 100 => 100,
    bird_dmg_down_iris: i16 = 100 => 100,
    animal_dmg_down_iris: i16 = 100 => 100,
    insect_dmg_down_iris: i16 = 100 => 100,
    magic_c_dmg_down_iris: i16 = 100 => 100,
    plant_dmg_down_iris: i16 = 100 => 100,
    water_a_dmg_down_iris: i16 = 100 => 100,
    machine_dmg_down_iris: i16 = 100 => 100,
    rock_dmg_down_iris: i16 = 100 => 100,
    element_dmg_down_iris: i16 = 100 => 100,
    undead_dmg_down_iris: i16 = 100 => 100,
    human_hit_up_iris: i16 = 100 => 100,
    bird_hit_up_iris: i16 = 100 => 100,
    animal_hit_up_iris: i16 = 100 => 100,
    insect_hit_up_iris: i16 = 100 => 100,
    magic_c_hit_up_iris: i16 = 100 => 100,
    plant_hit_up_iris: i16 = 100 => 100,
    water_a_hit_up_iris: i16 = 100 => 100,
    machine_hit_up_iris: i16 = 100 => 100,
    rock_hit_up_iris: i16 = 100 => 100,
    element_hit_up_iris: i16 = 100 => 100,
    undead_hit_up_iris: i16 = 100 => 100,
    // Multipliers in percent: reset to 100 (neutral), so a race-avoid iris ability takes effect at any value.
    human_avoid_up_iris: i16 = 100 => 100,
    bird_avoid_up_iris: i16 = 100 => 100,
    animal_avoid_up_iris: i16 = 100 => 100,
    insect_avoid_up_iris: i16 = 100 => 100,
    magic_c_avoid_up_iris: i16 = 100 => 100,
    plant_avoid_up_iris: i16 = 100 => 100,
    water_a_avoid_up_iris: i16 = 100 => 100,
    machine_avoid_up_iris: i16 = 100 => 100,
    rock_avoid_up_iris: i16 = 100 => 100,
    element_avoid_up_iris: i16 = 100 => 100,
    undead_avoid_up_iris: i16 = 100 => 100,
    // Reset to 0 by `clear_item`, so bonuses added with `+=` on each equipment recalculation do not accumulate.
    human_cri_up_iris: i16 = 0 => 0,
    bird_cri_up_iris: i16 = 0 => 0,
    animal_cri_up_iris: i16 = 0 => 0,
    insect_cri_up_iris: i16 = 0 => 0,
    magic_c_cri_up_iris: i16 = 0 => 0,
    plant_cri_up_iris: i16 = 0 => 0,
    water_a_cri_up_iris: i16 = 0 => 0,
    machine_cri_up_iris: i16 = 0 => 0,
    rock_cri_up_iris: i16 = 0 => 0,
    element_cri_up_iris: i16 = 0 => 0,
    undead_cri_up_iris: i16 = 0 => 0,
    pt_dmg_up_iris: i16 = 100 => 100,
    pt_dmg_down_iris: i16 = 100 => 100,
    min_atk1_iris: i16 = 0 => 0,
    min_atk2_iris: i16 = 0 => 0,
    min_atk3_iris: i16 = 0 => 0,
    max_atk1_iris: i16 = 0 => 0,
    max_atk2_iris: i16 = 0 => 0,
    max_atk3_iris: i16 = 0 => 0,
    min_matk_iris: i16 = 0 => 0,
    max_matk_iris: i16 = 0 => 0,
    min_atk1_rate_iris: i16 = 100 => 100,
    min_atk2_rate_iris: i16 = 100 => 100,
    min_atk3_rate_iris: i16 = 100 => 100,
    max_atk1_rate_iris: i16 = 100 => 100,
    max_atk2_rate_iris: i16 = 100 => 100,
    max_atk3_rate_iris: i16 = 100 => 100,
    min_matk_rate_iris: i16 = 100 => 100,
    max_matk_rate_iris: i16 = 100 => 100,
    def_iris: i16 = 0 => 0,
    mdef_iris: i16 = 0 => 0,
    def_add_iris: i16 = 0 => 0,
    mdef_add_iris: i16 = 0 => 0,
    guard_iris: i16 = 0 => 0,
    volume_iris: i16 = 0 => 0,
    payl_add_iris: i16 = 0 => 0,
    volume_add_iris: i16 = 0 => 0,
    hit_melee_iris: i16 = 0 => 0,
    hit_ranged_iris: i16 = 0 => 0,
    hit_critical_iris: i16 = 0 => 0,
    hit_melee_rate_iris: i16 = 100 => 100,
    hit_ranged_rate_iris: i16 = 100 => 100,
    hit_critical_rate_iris: i16 = 100,
    avoid_melee_iris: i16 = 0 => 0,
    avoid_ranged_iris: i16 = 0 => 0,
    avoid_critical_iris: i16 = 0 => 0,
    avoid_melee_rate_iris: i16 = 100 => 100,
    avoid_ranged_rate_iris: i16 = 100 => 100,
    cspd_iris: i16 = 0 => 0,
    cspd_rate_iris: i16 = 100 => 100,
    str_iris: i16 = 0 => 0,
    dex_iris: i16 = 0 => 0,
    int_iris: i16 = 0 => 0,
    vit_iris: i16 = 0 => 0,
    agi_iris: i16 = 0 => 0,
    mag_iris: i16 = 0 => 0,
    hp_iris: i16 = 0 => 0,
    sp_iris: i16 = 0 => 0,
    mp_iris: i16 = 0 => 0,
    payl_iris: i16 = 0 => 0,
    hp_rate_iris: i16 = 100 => 100,
    sp_rate_iris: i16 = 100 => 100,
    mp_rate_iris: i16 = 100 => 100,
    sp_rate_down_iris: i16 = 100 => 100,
    mp_rate_down_iris: i16 = 100 => 100,
    speed_iris: i32 = 0 => 0,
    min_atk1_skill: i16 = 0,
    min_atk2_skill: i16 = 0,
    min_atk3_skill: i16 = 0,
    max_atk1_skill: i16 = 0,
    max_atk2_skill: i16 = 0,
    max_atk3_skill: i16 = 0,
    min_matk_skill: i16 = 0,
    max_matk_skill: i16 = 0,
    min_atk1_rate_skill: i16 = 100,
    min_atk2_rate_skill: i16 = 100,
    min_atk3_rate_skill: i16 = 100,
    max_atk1_rate_skill: i16 = 100,
    max_atk2_rate_skill: i16 = 100,
    max_atk3_rate_skill: i16 = 100,
    min_matk_rate_skill: i16 = 100,
    max_matk_rate_skill: i16 = 100,
    def_skill: i16 = 0,
    def_add_skill: i16 = 0,
    mdef_skill: i16 = 0,
    mdef_add_skill: i16 = 0,
    guard_skill: i16 = 0,
    hit_melee_skill: i16 = 0,
    hit_ranged_skill: i16 = 0,
    hit_magic_skill: i16 = 0,
    hit_critical_skill: i16 = 0,
    avoid_melee_skill: i16 = 0,
    avoid_ranged_skill: i16 = 0,
    avoid_magic_skill: i16 = 0,
    avoid_critical_skill: i16 = 0,
    aspd_skill: i16 = 0,
    cspd_skill: i16 = 0,
    cspd_rate_skill: i16 = 100,
    str_skill: i16 = 0,
    dex_skill: i16 = 0,
    int_skill: i16 = 0,
    vit_skill: i16 = 0,
    agi_skill: i16 = 0,
    mag_skill: i16 = 0,
    hp_skill: i16 = 0,
    sp_skill: i16 = 0,
    mp_skill: i16 = 0,
    hp_recover_skill: i16 = 0,
    sp_recover_skill: i16 = 0,
    mp_recover_skill: i16 = 0,
    cri_skill: i16 = 0,
    cri_skill_rate: i16 = 0,
    criavd_skill: i16 = 0,
    speed_skill: i32 = 0,
    aspd_skill_perc: f32 = 0.0,
    hit_melee_another: i16 = 0,
    hit_ranged_another: i16 = 0,
    avoid_melee_another: i16 = 0,
    avoid_ranged_another: i16 = 0,
    def_add_another: i16 = 0,
    mdef_add_another: i16 = 0,
    hp_another: i16 = 0,
    sp_another: i16 = 0,
    mp_another: i16 = 0,
    str_another: i16 = 0,
    dex_another: i16 = 0,
    int_another: i16 = 0,
    vit_another: i16 = 0,
    agi_another: i16 = 0,
    mag_another: i16 = 0,
    min_atk1_another: i16 = 0,
    min_atk2_another: i16 = 0,
    min_atk3_another: i16 = 0,
    max_atk1_another: i16 = 0,
    max_atk2_another: i16 = 0,
    max_atk3_another: i16 = 0,
    min_matk_another: i16 = 0,
    max_matk_another: i16 = 0,
    hit_melee_tamaire: i16 = 0,
    hit_ranged_tamaire: i16 = 0,
    avoid_melee_tamaire: i16 = 0,
    avoid_ranged_tamaire: i16 = 0,
    def_add_tamaire: i16 = 0,
    mdef_add_tamaire: i16 = 0,
    hp_tamaire: i16 = 0,
    sp_tamaire: i16 = 0,
    mp_tamaire: i16 = 0,
    min_atk1_tamaire: i16 = 0,
    min_atk2_tamaire: i16 = 0,
    min_atk3_tamaire: i16 = 0,
    max_atk1_tamaire: i16 = 0,
    max_atk2_tamaire: i16 = 0,
    max_atk3_tamaire: i16 = 0,
    min_matk_tamaire: i16 = 0,
    max_matk_tamaire: i16 = 0,
    aspd_tamaire: i16 = 0,
    cspd_tamaire: i16 = 0,
    hit_melee_tit: i16 = 0,
    hit_ranged_tit: i16 = 0,
    avoid_melee_tit: i16 = 0,
    avoid_ranged_tit: i16 = 0,
    cri_tit: i16 = 0,
    def_add_tit: i16 = 0,
    mdef_add_tit: i16 = 0,
    hp_tit: i16 = 0,
    sp_tit: i16 = 0,
    mp_tit: i16 = 0,
    hprecov_tit: i16 = 0,
    mprecov_tit: i16 = 0,
    sprecov_tit: i16 = 0,
    str_tit: i16 = 0,
    dex_tit: i16 = 0,
    int_tit: i16 = 0,
    vit_tit: i16 = 0,
    agi_tit: i16 = 0,
    mag_tit: i16 = 0,
    min_atk1_tit: i16 = 0,
    min_atk2_tit: i16 = 0,
    min_atk3_tit: i16 = 0,
    max_atk1_tit: i16 = 0,
    max_atk2_tit: i16 = 0,
    max_atk3_tit: i16 = 0,
    min_matk_tit: i16 = 0,
    max_matk_tit: i16 = 0,
    cri_avoid_tit: i16 = 0,
    hit_magic_tit: i16 = 0,
    avoid_magic_tit: i16 = 0,
    aspd_tit: i16 = 0,
    cspd_tit: i16 = 0,
    hit_melee_petpy: i16 = 0,
    hit_ranged_petpy: i16 = 0,
    avoid_melee_petpy: i16 = 0,
    avoid_ranged_petpy: i16 = 0,
    cspd_petpy: i16 = 0,
    aspd_petpy: i16 = 0,
    def_add_petpy: i16 = 0,
    mdef_add_petpy: i16 = 0,
    hp_petpy: i16 = 0,
    sp_petpy: i16 = 0,
    mp_petpy: i16 = 0,
    min_atk1_petpy: i16 = 0,
    min_atk2_petpy: i16 = 0,
    min_atk3_petpy: i16 = 0,
    max_atk1_petpy: i16 = 0,
    max_atk2_petpy: i16 = 0,
    max_atk3_petpy: i16 = 0,
    min_matk_petpy: i16 = 0,
    max_matk_petpy: i16 = 0,
    str_chip: i16 = 0 => 0,
    dex_chip: i16 = 0 => 0,
    int_chip: i16 = 0 => 0,
    vit_chip: i16 = 0 => 0,
    agi_chip: i16 = 0 => 0,
    mag_chip: i16 = 0 => 0,
    min_atk1_mario: i16 = 0,
    min_atk2_mario: i16 = 0,
    min_atk3_mario: i16 = 0,
    max_atk1_mario: i16 = 0,
    max_atk2_mario: i16 = 0,
    max_atk3_mario: i16 = 0,
    min_matk_mario: i16 = 0,
    max_matk_mario: i16 = 0,
    str_mario: i16 = 0,
    dex_mario: i16 = 0,
    int_mario: i16 = 0,
    vit_mario: i16 = 0,
    agi_mario: i16 = 0,
    mag_mario: i16 = 0,
    def_mario: i16 = 0,
    def_add_mario: i16 = 0,
    mdef_mario: i16 = 0,
    mdef_add_mario: i16 = 0,
    hp_mario: i16 = 0,
    sp_mario: i16 = 0,
    mp_mario: i16 = 0,
    hp_recover_mario: i16 = 0,
    mp_recover_mario: i16 = 0,
    heal_70up_iris: i16 = 0 => 0,
    atk_70up_iris: i16 = 0 => 0,
    atkup_job40_iris: i16 = 0 => 0,
    spweap_atkup_iris: i16 = 0 => 0,
    heal_attacked_iris: i16 = 0 => 0,
    mammon_iris: i16 = 0 => 0,
    playman: i16 = 0 => 0,
    magic_reduce_rate: f32 = 0.0,
    physical_reduce_rate: f32 = 0.0 => 0.0,
    speedenchantcspdbonus: i16 = 0,
    communioncspdbonus: i16 = 0,
    control_rate_bonus: i16 = 0,
    weapon_rate: f32 = 100.0,
    attack_type: AttackType = AttackType::Blow,
    attack_stamp: Instant = Instant::now(),
    attacking_actors: Vec<ActorKey> = Vec::new(),
    buy_rate: i16 = 0,
    sell_rate: i16 = 0,
    undead: bool = false,
    combo_skill: i16 = 0,
    combo_rate_skill: i16 = 0,
    damage_atk1_discount: f32 = 0.0,
    damage_atk2_discount: f32 = 0.0,
    damage_atk3_discount: f32 = 0.0,
    zen_list: Vec<u16> = Vec::new(),
    dark_zen_list: Vec<u16> = Vec::new(),
    double_up_list: Vec<u16> = Vec::new(),
    delay_cancel_list: HashMap<u16, i32> = HashMap::new(),
    damage_up_lv: u8 = 0,
    cri_up_lv: u8 = 0,
    ease_ct_lv: i32 = 0,
    pressure_lv: i32 = 0,
    reflex_odds: f32 = 0.0,
    blocking_lv: u8 = 0,
    purger_lv: u8 = 0,
    syaringan_rate: u8 = 0,
    nooheito_rate: u8 = 0,
    harvest_master_lv: u8 = 0,
    hatred_up_rate: u8 = 0,
    miss_revenge_rate: u8 = 0,
    miss_revenge_hit: bool = false,
    plus_element_rate: f32 = 0.0,
    force_master_lv: u8 = 0,
    element_damage_up_rate: f32 = 0.0,
    contract_lv: u8 = 0,
    cardinal_rank: f32 = 0.0,
    auto_revive_rate: i16 = 0,
    neutral_damage_down_rate: u8 = 0,
    element_damage_down_rate: u8 = 0,
    possession_take_over: i16 = 0,
    possession_cancel: i16 = 0,
    min_atk1_possession: i16 = 0,
    min_atk2_possession: i16 = 0,
    min_atk3_possession: i16 = 0,
    max_atk1_possession: i16 = 0,
    max_atk2_possession: i16 = 0,
    max_atk3_possession: i16 = 0,
    min_matk_possession: i16 = 0,
    max_matk_possession: i16 = 0,
    hit_melee_possession: i16 = 0,
    hit_ranged_possession: i16 = 0,
    avoid_melee_possession: i16 = 0,
    avoid_ranged_possession: i16 = 0,
    hp_possession: i16 = 0,
    sp_possession: i16 = 0,
    mp_possession: i16 = 0,
    def_possession: i16 = 0,
    def_add_possession: i16 = 0,
    mdef_possession: i16 = 0,
    mdef_add_possession: i16 = 0,
    elements_item: ElementArray<i32> = ElementArray::default() => ElementArray::default(),
    attack_elements_item: ElementArray<i32> = ElementArray::default() => ElementArray::default(),
    elements_iris: ElementArray<i32> = ElementArray::default() => ElementArray::default(),
    attackelements_iris: ElementArray<i32> = ElementArray::default() => ElementArray::default(),
    elements_skill: ElementArray<i32> = ElementArray::default(),
    attack_elements_skill: ElementArray<i32> = ElementArray::default(),
    additions: AdditionMap = AdditionMap::default(),
    skill_rate: HashMap<u32, i32> = HashMap::new() => HashMap::new(),
    skill_damage: HashMap<u32, i64> = HashMap::new() => HashMap::new(),
    add_race: HashMap<u8, i32> = HashMap::new() => HashMap::new(),
    sub_race: HashMap<u8, i32> = HashMap::new() => HashMap::new(),
    add_element: HashMap<u8, i32> = HashMap::new() => HashMap::new(),
    sub_element: HashMap<u8, i32> = HashMap::new() => HashMap::new(),
}

impl Status {
    /// The effective `str_chip`..`mag_chip` value: the stored chip only when the owner is a PC of race DEM in a form
    /// other than the normal form, else 0. Writes go straight to the `*_chip` fields.
    pub fn chip(&self, s: Stat, is_pc_dem_machina: bool) -> i16 {
        if !is_pc_dem_machina {
            return 0;
        }
        match s {
            Stat::Str => self.str_chip,
            Stat::Dex => self.dex_chip,
            Stat::Int => self.int_chip,
            Stat::Vit => self.vit_chip,
            Stat::Agi => self.agi_chip,
            Stat::Mag => self.mag_chip,
        }
    }
}

/// Bonus points needed to raise a stat from `current` by one: `ceil((current + 1) / 6)`.
pub fn required_bonus_point(current: u16) -> u16 {
    (u32::from(current) + 1).div_ceil(6) as u16
}

/// Bonus points needed to raise a stat from `start` to `stat`; intentional: the sum is truncated to `u16`.
pub fn total_bonus_point_for_stats(start: u16, stat: u16) -> u16 {
    (start..stat)
        .map(|i| u32::from(required_bonus_point(i)))
        .sum::<u32>() as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::global::Element;

    #[test]
    fn s1_defaults() {
        let s = Status::default();
        assert_eq!(s.hate_rate, 1.0);
        assert_eq!(s.damage_rate, 1.0);
        assert_eq!(s.weapon_rate, 100.0);
        assert_eq!(s.atk1_rate_item, 100);
        assert_eq!(s.hp_rate_item, 100i32);
        assert_eq!(s.avoid_end_rate, 100);
        assert_eq!(s.human_avoid_up_iris, 100);
        assert_eq!(s.human_cri_up_iris, 0);
        assert_eq!(s.foot_iris, 100);
        assert_eq!(s.min_atk1, 0);
        assert_eq!(s.elements_skill.0, [0; 7]);
        assert_eq!(s.hit_critical_rate_iris, 100);
        assert_eq!(s.attack_type, AttackType::Blow);
        assert!(s.additions.is_empty());
    }

    #[test]
    fn clear_item_b1_b2_fixed() {
        let mut s = Status {
            human_avoid_up_iris: 7,
            human_cri_up_iris: 5,
            str_item: 3,
            ..Status::default()
        };
        s.skill_rate.insert(2543, 300);
        s.clear_item();
        assert_eq!(s.human_avoid_up_iris, 100);
        assert_eq!(s.human_cri_up_iris, 0);
        assert_eq!(s.str_item, 0);
        assert!(s.skill_rate.is_empty());
    }

    #[test]
    fn clear_item_keeps_skill_bonus() {
        let mut s = Status {
            str_skill: 9,
            ..Status::default()
        };
        s.elements_skill[Element::Fire] = 4;
        s.elements_item[Element::Fire] = 4;
        s.hit_critical_rate_iris = 50;
        s.clear_item();
        assert_eq!(s.str_skill, 9);
        assert_eq!(s.elements_skill[Element::Fire], 4);
        assert_eq!(s.elements_item[Element::Fire], 0);
        assert_eq!(s.hit_critical_rate_iris, 50); // intentional: `clear_item` leaves this one alone
    }

    #[test]
    fn s4_chip() {
        let s = Status {
            str_chip: 5,
            ..Status::default()
        };
        assert_eq!(s.chip(Stat::Str, true), 5);
        assert_eq!(s.chip(Stat::Str, false), 0);
    }

    #[test]
    fn s5_required_bonus_point() {
        let got: Vec<u16> = [0, 5, 6, 11, 12]
            .into_iter()
            .map(required_bonus_point)
            .collect();
        assert_eq!(got, [1, 1, 2, 2, 3]);
        assert_eq!(required_bonus_point(u16::MAX), 10923);
    }

    #[test]
    fn total_bonus_point() {
        assert_eq!(total_bonus_point_for_stats(1, 13), 20);
        assert_eq!(total_bonus_point_for_stats(13, 1), 0);
    }

    /// `clear_item` touches exactly the item, iris, chip and Ygg-card bonus fields.
    #[test]
    fn clear_item_field_set() {
        let races = [
            "human", "bird", "animal", "insect", "magic_c", "plant", "water_a", "machine", "rock",
            "element", "undead",
        ];
        let mut want: Vec<String> = Vec::new();
        let mut add = |s: &str| want.extend(s.split_whitespace().map(String::from));
        // 1. _item group
        add("atk1_item atk2_item atk3_item matk_item def_item mdef_item def_add_item mdef_add_item guard_item
             hit_melee_item hit_ranged_item hit_magic_item hit_critical_item avoid_melee_item avoid_ranged_item
             avoid_magic_item avoid_critical_item aspd_item cspd_item str_item dex_item vit_item int_item agi_item
             mag_item hp_item sp_item mp_item payl_item speed_item hp_recover_item mp_recover_item sp_recover_item
             cri_item criavd_item");
        // 2. _item rates
        add(
            "atk1_rate_item atk2_rate_item atk3_rate_item matk_rate_item hp_rate_item sp_rate_item mp_rate_item",
        );
        // 3. chips
        add("str_chip dex_chip vit_chip int_chip agi_chip mag_chip");
        // 4. element maps and keyed bonus maps
        add(
            "elements_item attack_elements_item skill_damage skill_rate add_race sub_race add_element sub_element",
        );
        // 5. Ygg cards
        add(
            "heal_70up_iris atk_70up_iris atkup_job40_iris spweap_atkup_iris heal_attacked_iris mammon_iris playman",
        );
        // 6. _iris flat
        add("min_atk1_iris min_atk2_iris min_atk3_iris max_atk1_iris max_atk2_iris max_atk3_iris min_matk_iris
             max_matk_iris def_iris mdef_iris def_add_iris mdef_add_iris guard_iris volume_iris payl_add_iris
             volume_add_iris hit_melee_iris hit_ranged_iris hit_critical_iris avoid_melee_iris avoid_ranged_iris
             avoid_critical_iris cspd_iris str_iris dex_iris vit_iris int_iris agi_iris mag_iris hp_iris sp_iris
             mp_iris payl_iris speed_iris weapon_add_iris weapon_add_rate_iris level_avoid_iris level_hit_iris");
        // 7. _iris rates
        add("min_atk1_rate_iris min_atk2_rate_iris min_atk3_rate_iris max_atk1_rate_iris max_atk2_rate_iris
             max_atk3_rate_iris min_matk_rate_iris max_matk_rate_iris cspd_rate_iris hp_rate_iris sp_rate_iris
             mp_rate_iris sp_rate_down_iris mp_rate_down_iris hit_melee_rate_iris hit_ranged_rate_iris
             avoid_melee_rate_iris avoid_ranged_rate_iris avoid_end_rate physical_rate_iris magic_rate_iris
             pt_dmg_down_iris pt_dmg_up_iris element_down_iris foot_iris potion_iris");
        // 8. per-race multipliers
        for kind in ["dmg_up", "dmg_down", "hit_up", "avoid_up", "cri_up"] {
            for r in races {
                add(&format!("{r}_{kind}_iris"));
            }
        }
        // 9. element arrays and physical reduction
        add("elements_iris attackelements_iris physical_reduce_rate");

        let mut got: Vec<String> = CLEAR_ITEM_FIELDS.iter().map(|s| s.to_string()).collect();
        want.sort();
        got.sort();
        assert_eq!(got, want);
    }

    #[derive(Debug)]
    struct Dummy(u32);
    impl AdditionObj for Dummy {
        fn as_any(&self) -> &dyn Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
    }

    #[test]
    fn addition_map() {
        let mut m = AdditionMap::default();
        assert!(m.insert("A".into(), Box::new(Dummy(1))).is_none());
        assert!(m.insert("B".into(), Box::new(Dummy(2))).is_none());
        assert!(m.insert("A".into(), Box::new(Dummy(3))).is_some());
        assert_eq!(m.keys().collect::<Vec<_>>(), ["A", "B"]);
        assert!(m.contains_key("B"));
        let d = m
            .get_mut("A")
            .and_then(|a| a.as_any_mut().downcast_mut::<Dummy>());
        if let Some(d) = d {
            d.0 += 1;
        }
        let a = m
            .get("A")
            .and_then(|a| a.as_any().downcast_ref::<Dummy>())
            .map(|d| d.0);
        assert_eq!(a, Some(4));
        assert!(m.remove("A").is_some());
        assert!(m.remove("A").is_none());
        assert_eq!(m.keys().collect::<Vec<_>>(), ["B"]);
        let s = Status {
            additions: m,
            ..Status::default()
        };
        assert!(s.clone().additions.is_empty());
    }
}
