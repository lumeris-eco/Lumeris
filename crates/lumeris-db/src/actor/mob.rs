//! Mob family: struct definitions. The functions that build them from the mob tables (`from_data`, `from_info`,
//! `ActorPet::new`, the shadow copy) live in `mob/`.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::common::ActorCommon;
use crate::global::{AbnormalArray, AttackType, ElementArray, Race};
use crate::ids::{ActorKey, CharId};
use crate::item::Item;
use crate::mob::{DropData, MobData};
use crate::skill::Skill;

/// A mob. `Default` is an empty mob with no base data.
#[derive(Debug, Clone, Default)]
pub struct ActorMob {
    pub base: ActorCommon,
    /// Mob table row; `None` for skill objects and XML golems.
    pub base_data: Option<Arc<MobData>>,
    /// Mob level. A plain field: it does not read `base_data`, so skill objects and XML golems without base data
    /// are safe to query.
    pub level: u8,
    /// Base and job EXP rewards (set only from a `MobInfo`).
    pub base_exp: u32,
    pub job_exp: u32,
    /// Has taken its first hit (runtime).
    pub first_defending: bool,
    /// Normal and special drop lists.
    pub drop_items: Vec<DropData>,
    pub drop_items_special: Vec<DropData>,
    /// Attack range. Not the shared `range` field.
    pub mob_range: f32,
    /// Owning actor (runtime). Pets and golems hide it with their own `owner_pc`; code that handles any mob reads
    /// this one.
    pub owner: Option<ActorKey>,
    /// Alternate-form id.
    pub another_id: u32,
    /// Ride id.
    pub ride_id: u32,
    /// Camp (faction) id.
    pub camp: u32,
    /// Attacked-for-event marker (runtime).
    pub attacked_for_event: u8,
    /// Target the mob attacks first (runtime).
    pub priority_target: Option<ActorKey>,
    /// Actor type ANOTHERMOB. A few summon skills set it after creation; it is the only change of actor type after an
    /// actor is built.
    pub another: bool,
    // Not kept: per-mob temp var holders and item stats.
    // Mob id, boss flag and base stats read `base_data`: inherent impl in `mob/actor.rs`.
}

/// Custom spawn values that override the mob table row.
#[derive(Debug, Clone)]
pub struct MobInfo {
    pub level: u8,
    pub range: f32,
    pub max_hp: u32,
    pub max_mp: u32,
    pub max_sp: u32,
    pub name: String,
    pub speed: u16,
    pub atk_min: u16,
    pub atk_max: u16,
    pub matk_min: u16,
    pub matk_max: u16,
    pub def: u16,
    pub mdef: u16,
    pub def_add: u16,
    pub mdef_add: u16,
    pub hit_magic: u16,
    pub hit_melee: u16,
    pub hit_ranged: u16,
    pub hit_critical: u16,
    pub avoid_magic: u16,
    pub avoid_melee: u16,
    pub avoid_ranged: u16,
    pub avoid_critical: u16,
    pub undead: bool,
    pub aspd: i16,
    pub cspd: i16,
    pub elements: ElementArray<i32>,
    /// Nine keys are pre-filled (all but skill-forbid); index 9 stays 0.
    pub abnormal: AbnormalArray<i16>,
    pub race: Race,
    pub attack_type: AttackType,
    pub base_exp: u32,
    pub job_exp: u32,
    pub drop_items: Vec<DropData>,
    pub drop_items_special: Vec<DropData>,
}

impl Default for MobInfo {
    fn default() -> Self {
        Self {
            level: 0,
            range: 0.0,
            max_hp: 0,
            max_mp: 0,
            max_sp: 0,
            name: String::new(),
            speed: 0,
            atk_min: 0,
            atk_max: 0,
            matk_min: 0,
            matk_max: 0,
            def: 0,
            mdef: 0,
            def_add: 0,
            mdef_add: 0,
            hit_magic: 0,
            hit_melee: 0,
            hit_ranged: 0,
            hit_critical: 0,
            avoid_magic: 0,
            avoid_melee: 0,
            avoid_ranged: 0,
            avoid_critical: 0,
            undead: false,
            aspd: 0,
            cspd: 0,
            elements: ElementArray::default(),
            abnormal: AbnormalArray::default(),
            race: Race::NONE,
            attack_type: AttackType::Blow,
            base_exp: 0,
            job_exp: 0,
            drop_items: Vec::new(),
            drop_items_special: Vec::new(),
        }
    }
}

/// A pet.
#[derive(Debug, Clone, Default)]
pub struct ActorPet {
    pub base: ActorMob,
    /// Owning PC (runtime). Hides `ActorMob::owner` for pets.
    pub owner_pc: Option<ActorKey>,
    /// Being ridden.
    pub ride: bool,
    /// Pet limits (`pet_limit.csv` row).
    pub limits: Option<Arc<MobData>>,
}

/// A shadow copy of a PC. Its owner is `ActorPet::owner_pc`.
#[derive(Debug, Clone, Default)]
pub struct ActorShadow {
    pub base: ActorPet,
}

/// A placed skill object.
#[derive(Debug, Clone)]
pub struct ActorSkill {
    pub base: ActorMob,
    /// Skill the object carries.
    pub skill: Skill,
    /// Actor that placed it.
    pub caster: ActorKey,
    /// Several objects of this skill may overlap.
    pub stackable: bool,
}

impl ActorSkill {
    /// New skill object for `skill`, placed by `caster`.
    pub fn new(skill: Skill, caster: ActorKey) -> Self {
        Self { base: ActorMob::default(), skill, caster, stackable: false }
    }
}

/// Golem shop kind; 2 is unused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum GolemType {
    Sell = 0,
    Buy = 1,
    Plant = 3,
    Mineral = 4,
    Food = 5,
    Magic = 6,
    TreasureBox = 7,
    Excavation = 8,
    Any = 9,
    Strange = 10,
    #[default]
    None = 0xFF,
}

/// One golem shop entry (price is `u32`, unlike `PlayerShopItem`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GolemShopItem {
    pub inventory_id: u32,
    pub item_id: u32,
    pub count: u16,
    pub price: u32,
}

/// A golem: a player shop or gathering robot.
#[derive(Debug, Clone)]
pub struct ActorGolem {
    pub base: ActorMob,
    /// AI mode.
    pub ai_mode: u8,
    /// The golem's own item, if any.
    pub item: Option<Item>,
    /// Shop title.
    pub title: String,
    /// Owning PC's char id (runtime); it survives the owner's logout.
    pub owner_pc: Option<CharId>,
    /// Shop kind.
    pub golem_type: GolemType,
    /// Buy limit in gold.
    pub buy_limit: u32,
    /// Motion id.
    pub motion: u16,
    /// Loop the motion.
    pub motion_loop: bool,
    /// Items for sale and items already sold.
    pub sell_shop: BTreeMap<u32, GolemShopItem>,
    pub sold_item: BTreeMap<u32, GolemShopItem>,
    /// Buy list and items already bought. Plain fields: assigning `buy_shop` has no side effects.
    pub buy_shop: BTreeMap<u32, GolemShopItem>,
    pub bought_item: BTreeMap<u32, GolemShopItem>,
}

impl Default for ActorGolem {
    /// Speed 410, sight range 1500.
    fn default() -> Self {
        let mut base = ActorMob::default();
        base.set_speed(410);
        base.sight_range = 1500;
        Self {
            base,
            ai_mode: 0,
            item: None,
            title: String::new(),
            owner_pc: None,
            golem_type: GolemType::None,
            buy_limit: 0,
            motion: 0,
            motion_loop: false,
            sell_shop: BTreeMap::new(),
            sold_item: BTreeMap::new(),
            buy_shop: BTreeMap::new(),
            bought_item: BTreeMap::new(),
        }
    }
}

deref_base!(
    ActorMob => ActorCommon,
    ActorPet => ActorMob,
    ActorShadow => ActorPet,
    ActorSkill => ActorMob,
    ActorGolem => ActorMob,
);
