//! `MobData`, one row shape for mobs, pets, partners-as-pets and pet limits.

use crate::global::{AbnormalArray, AttackType, ElementArray, Race};

use super::drop::DropData;
use super::mob_type::MobType;

/// Immutable after load; actors hold it as `Arc<MobData>`. A shadow owns a private copy (`Arc::make_mut`).
#[derive(Debug, Clone, PartialEq)]
pub struct MobData {
    pub id: u32,
    pub name: String,
    /// Client-visible through the player's `trance_id`.
    pub pictid: u32,
    pub mob_type: MobType,
    /// Mobs only; always one flag, never OR-ed.
    pub race: Race,
    pub attack_type: AttackType,
    pub boss: bool,
    pub fly: bool,
    pub undead: bool,
    pub hp: u32,
    pub mp: u32,
    pub sp: u32,
    pub level: u8,
    pub atk_min: u16,
    pub atk_max: u16,
    pub matk_min: u16,
    pub matk_max: u16,
    pub def: u16,
    pub def_add: u16,
    pub mdef: u16,
    pub mdef_add: u16,
    pub str: u16,
    pub mag: u16,
    pub vit: u16,
    pub dex: u16,
    pub agi: u16,
    pub intel: u16,
    pub cri: u16,
    pub criavd: u16,
    pub hit_melee: u16,
    pub hit_ranged: u16,
    pub hit_magic: u16,
    pub avoid_melee: u16,
    pub avoid_ranged: u16,
    pub avoid_magic: u16,
    pub speed: u16,
    pub aspd: i16,
    pub cspd: i16,
    pub resilience: i32,
    /// Melee reach of the mob AI.
    pub range: f32,
    pub base_exp: u32,
    pub job_exp: u32,
    pub drop_items: Vec<DropData>,
    pub drop_items_special: Vec<DropData>,
    /// All zeros for pets (pets never copy it).
    pub elements: ElementArray<i32>,
    /// Keys 0..8 for mobs; the skill-forbid entry stays 0.
    pub abnormal_status: AbnormalArray<i16>,
    pub stamp_drop: Option<DropData>,
    pub guide_flag: u8,
    /// Client-visible (`monster_guide_new_record`, 0x2289).
    pub guide_id: i16,
    // not kept (nothing reads them): mob size, physical and magic reduce, drop rate (load-time only), AI mode
}

impl Default for MobData {
    fn default() -> Self {
        Self {
            id: 0,
            name: String::new(),
            pictid: 0,
            mob_type: MobType::default(),
            race: Race::NONE,
            attack_type: AttackType::Blow,
            boss: false,
            fly: false,
            undead: false,
            hp: 0,
            mp: 0,
            sp: 0,
            level: 0,
            atk_min: 0,
            atk_max: 0,
            matk_min: 0,
            matk_max: 0,
            def: 0,
            def_add: 0,
            mdef: 0,
            mdef_add: 0,
            str: 0,
            mag: 0,
            vit: 0,
            dex: 0,
            agi: 0,
            intel: 0,
            cri: 0,
            criavd: 0,
            hit_melee: 0,
            hit_ranged: 0,
            hit_magic: 0,
            avoid_melee: 0,
            avoid_ranged: 0,
            avoid_magic: 0,
            speed: 0,
            aspd: 0,
            cspd: 0,
            resilience: 0,
            range: 0.0,
            base_exp: 0,
            job_exp: 0,
            drop_items: Vec::new(),
            drop_items_special: Vec::new(),
            elements: ElementArray::default(),
            abnormal_status: AbnormalArray::default(),
            stamp_drop: None,
            guide_flag: 0,
            guide_id: 0,
        }
    }
}

/// The race of a mob type name: first substring hit wins, `WATER_ANIMAL` before `ANIMAL`.
pub fn race_of(type_str: &str) -> Race {
    const ORDER: [(&str, Race); 11] = [
        ("HUMAN", Race::HUMAN),
        ("PLANT", Race::PLANT),
        ("ELEMENT", Race::ELEMENT),
        ("ROCK", Race::ROCK),
        ("UNDEAD", Race::UNDEAD),
        ("BIRD", Race::BIRD),
        ("INSECT", Race::INSECT),
        ("MAGIC_CREATURE", Race::MAGIC_CREATURE),
        ("MACHINE", Race::MACHINE),
        ("WATER_ANIMAL", Race::WATER_ANIMAL),
        ("ANIMAL", Race::ANIMAL),
    ];
    ORDER.iter().find(|(n, _)| type_str.contains(n)).map_or(Race::NONE, |&(_, r)| r)
}
