//! Enums and helpers shared across modules. Discriminants must stay as they are: they reach the wire and the DB.

use std::ops::{Index, IndexMut};

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};

macro_rules! byte_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident = $n:expr),* $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u8)]
        pub enum $name { $($v = $n),* }
        impl $name {
            pub const ALL: &[$name] = &[$($name::$v),*];
            pub fn from_u8(b: u8) -> Option<Self> {
                match b { $($n => Some(Self::$v),)* _ => None }
            }
        }
    };
}

byte_enum!(
    /// Attack and defence elements.
    Element { Neutral = 0, Fire = 1, Water = 2, Wind = 3, Earth = 4, Holy = 5, Dark = 6 }
);
byte_enum!(
    /// Abnormal status ids.
    AbnormalStatus {
        Poison = 0, Stone = 1, Paralyse = 2, Sleep = 3, Silence = 4, MoveSpeedDown = 5, Confused = 6, Frozen = 7,
        Stun = 8, SkillForbid = 9,
    }
);
byte_enum!(
    /// Physical attack type.
    AttackType { Blow = 0, Slash = 1, Stab = 2 }
);
byte_enum!(
    /// DEM form.
    DemForm { Normal = 0, Machina = 1, None = 2 }
);
byte_enum!(
    /// Job type of a job line.
    JobType { Novice = 0, Fighter = 1, SpellUser = 2, BackPacker = 3, None = 4 }
);
byte_enum!(
    /// Actor type. Derived from the actor variant, never stored.
    ActorType {
        Pc = 0, Mob = 1, Item = 2, Pet = 3, Skill = 4, Shadow = 5, Event = 6, Furniture = 7, Golem = 8,
        FurnitureUnit = 9, Partner = 10, AnotherMob = 11,
    }
);
byte_enum!(
    /// Possession slot.
    PossessionPosition { RightHand = 0, LeftHand = 1, Neck = 2, Chest = 3, None = 0xFF }
);

/// Player race.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum PcRace {
    Emil = 0,
    Titania = 1,
    Dominion = 2,
    Dem = 3,
    None = 4,
}

/// Player gender.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum PcGender {
    Male = 0,
    Female = 1,
    None = 2,
}

impl PcRace {
    /// Playable races only: login treats `None` like any unknown byte (no start settings exist for it).
    pub fn from_u8(b: u8) -> Option<Self> {
        [Self::Emil, Self::Titania, Self::Dominion, Self::Dem].get(usize::from(b)).copied()
    }
}

impl PcGender {
    /// `Male`/`Female` only, see [`PcRace::from_u8`].
    pub fn from_u8(b: u8) -> Option<Self> {
        [Self::Male, Self::Female].get(usize::from(b)).copied()
    }
}

/// Mob race, a bit-flag set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct Race(pub u16);

impl Race {
    pub const NONE: Race = Race(0);
    pub const HUMAN: Race = Race(1);
    pub const PLANT: Race = Race(2);
    pub const ELEMENT: Race = Race(4);
    pub const ROCK: Race = Race(8);
    pub const UNDEAD: Race = Race(16);
    pub const BIRD: Race = Race(32);
    pub const INSECT: Race = Race(64);
    pub const ANIMAL: Race = Race(128);
    pub const MAGIC_CREATURE: Race = Race(256);
    pub const MACHINE: Race = Race(512);
    pub const WATER_ANIMAL: Race = Race(1024);
}

/// Player job. Open newtype: the DB stores any value and undefined values are kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[repr(transparent)]
pub struct PcJob(pub u16);

macro_rules! pc_jobs {
    ($($name:ident = $v:expr),* $(,)?) => {
        impl PcJob {
            $(pub const $name: PcJob = PcJob($v);)*
            const NAMES: &[(&str, PcJob)] = &[$((stringify!($name), PcJob($v))),*];
        }
    };
}

pc_jobs! {
    NOVICE = 0,
    SWORDMAN = 1,
    BLADEMASTER = 3,
    BOUNTYHUNTER = 5,
    GLADIATOR = 7,
    FENCER = 11,
    KNIGHT = 13,
    DARKSTALKER = 15,
    GUARDIAN = 17,
    SCOUT = 21,
    ASSASSIN = 23,
    COMMAND = 25,
    ERASER = 27,
    ARCHER = 31,
    STRIKER = 33,
    GUNNER = 35,
    HAWKEYE = 37,
    WIZARD = 41,
    SORCERER = 43,
    SAGE = 45,
    FORCEMASTER = 47,
    SHAMAN = 51,
    ELEMENTER = 53,
    ENCHANTER = 55,
    ASTRALIST = 57,
    VATES = 61,
    DRUID = 63,
    BARD = 65,
    CARDINAL = 67,
    WARLOCK = 71,
    CABALIST = 73,
    NECROMANCER = 75,
    SOULTAKER = 77,
    TATARABE = 81,
    BLACKSMITH = 83,
    MACHINERY = 85,
    MAESTRO = 87,
    FARMASIST = 91,
    ALCHEMIST = 93,
    MARIONEST = 95,
    HARVEST = 97,
    RANGER = 101,
    EXPLORER = 103,
    TREASUREHUNTER = 105,
    STRIDER = 107,
    MERCHANT = 111,
    TRADER = 113,
    GAMBLER = 115,
    ROYALDEALER = 117,
    JOKER = 120,
    BREEDER = 1041,
    GARDNER = 1042,
    NONE = 1043,
}

impl PcJob {
    /// The job's constant name, or the decimal value when undefined (no flag splitting).
    pub fn name(self) -> String {
        Self::NAMES.iter().find(|(_, j)| *j == self).map_or_else(|| self.0.to_string(), |(n, _)| (*n).to_owned())
    }

    /// Case-insensitive parse: a number (undefined values kept), or a comma list of job names OR-ed together.
    pub fn parse(s: &str) -> Option<PcJob> {
        let s = s.trim();
        if s.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+') {
            return crate::data::num::parse_int(s).map(PcJob);
        }
        s.split(',').try_fold(PcJob(0), |acc, part| {
            let part = part.trim();
            Self::NAMES.iter().find(|(n, _)| n.eq_ignore_ascii_case(part)).map(|&(_, j)| PcJob(acc.0 | j.0))
        })
    }
}

/// Motion (emote) ids. Open newtype: data and packets carry raw numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct MotionType(pub u16);

impl MotionType {
    pub const NONE: MotionType = MotionType(0);
    pub const STAND: MotionType = MotionType(0x6F);
    pub const TIRED: MotionType = MotionType(0x70);
    pub const BYE: MotionType = MotionType(0x71);
    pub const SPEAK: MotionType = MotionType(0x83);
    pub const NOD: MotionType = MotionType(0x84);
    pub const JOY: MotionType = MotionType(0x85);
    pub const NO_NO: MotionType = MotionType(0x86);
    pub const SIT: MotionType = MotionType(0x87);
    pub const RELAX: MotionType = MotionType(0x88);
    pub const YAHOO: MotionType = MotionType(0x89);
    pub const JUMP: MotionType = MotionType(0x8A);
    pub const TURN1: MotionType = MotionType(0x8C);
    pub const TURN2: MotionType = MotionType(0x8D);
    pub const DOGEZA: MotionType = MotionType(0x99);
    pub const DISAPPOINT: MotionType = MotionType(0x9E);
    pub const BOW: MotionType = MotionType(0x9F);
    pub const SLUMP: MotionType = MotionType(0xA0);
    pub const CHAIR: MotionType = MotionType(0xBE);
    pub const BREAK: MotionType = MotionType(0xD1);
    pub const PON: MotionType = MotionType(0xD2);
    pub const DEAD: MotionType = MotionType(0x16B);
}

/// Per-element values, indexed by [`Element`] only. Order is the [`Element`] discriminant order.
///
/// ```compile_fail
/// let a = lumeris_db::global::ElementArray::<i32>::default();
/// let _ = a[0usize];
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ElementArray<T>(pub [T; 7]);

impl<T> Index<Element> for ElementArray<T> {
    type Output = T;
    fn index(&self, e: Element) -> &T {
        &self.0[e as usize]
    }
}

impl<T> IndexMut<Element> for ElementArray<T> {
    fn index_mut(&mut self, e: Element) -> &mut T {
        &mut self.0[e as usize]
    }
}

/// Per-abnormal-status values, indexed by [`AbnormalStatus`] only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AbnormalArray<T>(pub [T; 10]);

impl<T> Index<AbnormalStatus> for AbnormalArray<T> {
    type Output = T;
    fn index(&self, a: AbnormalStatus) -> &T {
        &self.0[a as usize]
    }
}

impl<T> IndexMut<AbnormalStatus> for AbnormalArray<T> {
    fn index_mut(&mut self, a: AbnormalStatus) -> &mut T {
        &mut self.0[a as usize]
    }
}

/// `0001-01-01 00:00:00`, the "never set" value of every timestamp field.
pub const DATETIME_MIN: NaiveDateTime = match NaiveDate::from_ymd_opt(1, 1, 1) {
    Some(d) => d.and_time(NaiveTime::MIN),
    None => panic!("0001-01-01 is a valid date"),
};

// The four helpers below convert between 16-bit world coordinates and map cells. intentional: the division is
// done in f32 and then added to an f64, which sets the rounding. `as u8` saturates; a valid cell never reaches 256.

pub fn pos_x16to8(pos: i16, width: u16) -> u8 {
    let tmp = f64::from((i32::from(pos) - 50) as f32 / 100.0) + f64::from(width) / 2.0;
    tmp.max(0.0) as u8
}

pub fn pos_y16to8(pos: i16, height: u16) -> u8 {
    let tmp = f64::from(-(i32::from(pos) + 50) as f32 / 100.0) + f64::from(height) / 2.0;
    tmp.max(0.0) as u8
}

pub fn pos_x8to16(pos: u8, width: u16) -> i16 {
    ((f64::from(pos) - f64::from(width) / 2.0) * 100.0 + 50.0) as i16
}

pub fn pos_y8to16(pos: u8, height: u16) -> i16 {
    (-(f64::from(pos) - f64::from(height) / 2.0) * 100.0 - 50.0) as i16
}

/// DB `char.dir`: degrees / 45, lossy.
pub fn dir_to_db(dir: u16) -> u8 {
    (dir / 45) as u8
}

/// DB `char.dir` back to degrees: `dir * 45`.
pub fn dir_from_db(dir: u8) -> u16 {
    u16::from(dir) * 45
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Undefined values keep their decimal text.
    #[test]
    fn pc_job_name_is_enum_to_string() {
        let n = |v| PcJob(v).name();
        assert_eq!([n(0), n(7), n(120), n(1043)], ["NOVICE", "GLADIATOR", "JOKER", "NONE"]);
        assert_eq!([n(2), n(1044), n(65535)], ["2", "1044", "65535"]);
    }

    #[test]
    fn position_vectors() {
        assert_eq!(pos_x8to16(128, 256), 50);
        assert_eq!(pos_y8to16(128, 256), -50);
        assert_eq!(pos_x16to8(50, 256), 128);
        assert_eq!(pos_y16to8(-50, 256), 128);
        assert_eq!(pos_y8to16(0, 256), 12750);
        assert_eq!(pos_y16to8(12750, 256), 0);
        assert_eq!(pos_x16to8(0, 255), 127);
        assert_eq!(pos_x8to16(127, 255), 0);
        assert_eq!(pos_x16to8(-20000, 256), 0);
        assert_eq!(dir_from_db(dir_to_db(270)), 270);
        assert_eq!(dir_to_db(359), 7);
        assert_eq!(dir_from_db(7), 315);
    }

    #[test]
    fn enum_values() {
        assert_eq!(Element::Dark as u8, 6);
        assert_eq!(Element::ALL.len(), 7);
        assert_eq!(AbnormalStatus::Frozen as u8, 7);
        assert_eq!(AbnormalStatus::SkillForbid as u8, 9);
        assert_eq!(AttackType::Stab as u8, 2);
        assert_eq!(ActorType::AnotherMob as u8, 11);
        assert_eq!(PossessionPosition::from_u8(0xFF), Some(PossessionPosition::None));
        assert_eq!(PcRace::from_u8(3), Some(PcRace::Dem));
        assert_eq!(PcRace::from_u8(4), None);
        assert_eq!(PcGender::from_u8(2), None);
    }

    #[test]
    fn arrays_index_by_enum() {
        let mut e = ElementArray::<i32>::default();
        e[Element::Fire] = 10;
        assert_eq!(e.0, [0, 10, 0, 0, 0, 0, 0]);
        let mut a = AbnormalArray::<i16>::default();
        a[AbnormalStatus::SkillForbid] = 3;
        assert_eq!(a.0[9], 3);
        assert_eq!(DATETIME_MIN.to_string(), "0001-01-01 00:00:00");
    }
}
