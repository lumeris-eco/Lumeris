//! `SkillData` (one level of one skill) and `Skill` (an owned skill instance).

use std::sync::Arc;

/// Skill flag bits of [`SkillData::flag`].
pub mod skill_flags {
    pub const NONE: u32 = 0;
    pub const NO_INTERRUPT: u32 = 0x1;
    pub const MAGIC: u32 = 0x2;
    pub const PHYSIC: u32 = 0x4;
    pub const PARTY_ONLY: u32 = 0x8;
    pub const ATTACK: u32 = 0x10;
    pub const CAN_HAS_TARGET: u32 = 0x20;
    pub const SUPPORT: u32 = 0x40;
    pub const HOLY: u32 = 0x80;
    pub const DEAD_ONLY: u32 = 0x200;
    pub const KIT_RELATED: u32 = 0x400;
    pub const NO_POSSESSION: u32 = 0x800;
    pub const NOT_BEEN_POSSESSED: u32 = 0x1000;
    pub const HEART_SKILL: u32 = 0x2000;
}

/// Equip-type flag names, bit `1 << index`.
pub const EQUIP_FLAG_NAMES: [&str; 27] = [
    "HAND",
    "SWORD",
    "SHORT_SWORD",
    "HAMMER",
    "AXE",
    "SPEAR",
    "THROW",
    "BOW",
    "SHIELD",
    "GUN",
    "BAG",
    "CLAW",
    "RAPIER",
    "KNUCKLE",
    "DUALGUN",
    "RIFLE",
    "STRINGS",
    "INSTRUMENT2",
    "ROPE",
    "CARD",
    "NONE",
    "BOOK",
    "STAFF",
    "ETC_WEAPON",
    "EQ_ALLSLOT",
    "HANDBAG",
    "LEFT_HANDBAGHANDBAG",
];

/// Equip flag bit for an item type name; `None` for a name that is not in [`EQUIP_FLAG_NAMES`].
pub fn equip_flag_by_name(name: &str) -> Option<u32> {
    EQUIP_FLAG_NAMES.iter().position(|n| *n == name).map(|i| 1 << i)
}

/// One level of one skill. Immutable once `SkillDb` is built; a skill that changes these values at cast time
/// carries its overrides per cast.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkillData {
    pub id: u32,
    pub name: String,
    pub active: bool,
    pub max_lv: u8,
    pub lv: u8,
    pub mp: u16,
    pub sp: u16,
    pub ep: u16,
    pub range: i8,
    pub target: u8,
    pub target2: u8,
    pub effect_range: u8,
    /// Not in `effect.ssp`: 0, except partner stubs (1 or 6).
    pub cast_range: u8,
    /// Equip-type bits (see [`EQUIP_FLAG_NAMES`]).
    pub equip_flag: u32,
    /// [`skill_flags`] bits, as stored in `effect.ssp`.
    pub flag: u32,
    /// Never loaded (always 0); the client sees a value only when a skill overrides it at cast time.
    pub effect: u32,
    pub cast_time: i32,
    pub delay: i32,
    pub single_cd: i32,
    // not read from `effect.ssp`: icon, description, job level, the extra flag, effect and animation fields, and
    // the fields of unknown meaning
}

/// An owned skill instance; `level` may differ from `data.lv` (`get_skill(id, 0)` is level 0 over lv-1 data).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Skill {
    pub data: Arc<SkillData>,
    pub level: u8,
    pub job_lv: u8,
    pub no_save: bool,
}

impl Skill {
    pub fn id(&self) -> u32 {
        self.data.id
    }

    fn has(&self, f: u32) -> bool {
        self.data.flag & f != 0
    }

    pub fn magical(&self) -> bool {
        self.has(skill_flags::MAGIC)
    }

    pub fn physical(&self) -> bool {
        self.has(skill_flags::PHYSIC)
    }

    pub fn party_only(&self) -> bool {
        self.has(skill_flags::PARTY_ONLY)
    }

    pub fn attack(&self) -> bool {
        self.has(skill_flags::ATTACK)
    }

    pub fn can_has_target(&self) -> bool {
        self.has(skill_flags::CAN_HAS_TARGET)
    }

    pub fn support(&self) -> bool {
        self.has(skill_flags::SUPPORT)
    }

    pub fn dead_only(&self) -> bool {
        self.has(skill_flags::DEAD_ONLY)
    }

    pub fn no_possession(&self) -> bool {
        self.has(skill_flags::NO_POSSESSION)
    }

    pub fn not_been_possessed(&self) -> bool {
        self.has(skill_flags::NOT_BEEN_POSSESSED)
    }
}
