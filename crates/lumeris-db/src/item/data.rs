//! `ItemData` and the item table: `DB/item*.csv`.

use std::io;
use std::path::Path;
use std::sync::Arc;

use encoding_rs::Encoding;

use super::addition::{ItemAddition, ItemAdditionDb};
use super::instance::{DEFAULT_RENTAL_TIME, Item};
use super::types::EquipSlot;
use super::{f_rows, num};
use crate::data::num::{enum_parse, parse_f32, parse_int};
use crate::data::{DataRoot, Dup, LoadStat, Table, text};
use crate::global::{AttackType, ElementArray, PcGender, PcJob, PcRace};

macro_rules! item_types {
    ($($name:ident),* $(,)?) => {
        /// Item types; no explicit values, so the value is the declaration ordinal.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        #[allow(non_camel_case_types)]
        #[repr(u8)]
        pub enum ItemType { #[default] $($name),* }

        impl ItemType {
            pub const ALL: &[ItemType] = &[$(ItemType::$name),*];
            const NAMES: &[&str] = &[$(stringify!($name)),*];
        }
    };
}

item_types!(
    NONE,
    POTION,
    FOOD,
    USE,
    PETFOOD,
    PETFOOD_MACHINE,
    PETFOOD_MAGIC_CREATURE,
    PETFOOD_HUMAN,
    PETFOOD_UNDEAD,
    PETFOOD_INSECT,
    PETFOOD_BIRD,
    PETFOOD_WATER_ANIMAL,
    IRIS_CARD,
    CSWAR_MARIO,
    BAIT_INSECT,
    BAIT_BIRD,
    BAIT_WATER_ANIMAL,
    BAIT_ANIMAL,
    SEED,
    SCROLL,
    MARIONETTE,
    GOLEM,
    ACCESORY_HEAD,
    ACCESORY_FACE,
    HELM,
    BOOTS,
    CLAW,
    HAMMER,
    ARMOR_UPPER,
    FULLFACE,
    LONGBOOTS,
    SHIELD,
    ONEPIECE,
    COSTUME,
    BODYSUIT,
    STAFF,
    SWORD,
    AXE,
    SPEAR,
    BOW,
    HANDBAG,
    GUN,
    ARMOR_LOWER,
    EQ_ALLSLOT,
    WEDDING,
    OVERALLS,
    FACEBODYSUIT,
    SLACKS,
    SHOES,
    HALFBOOTS,
    ACCESORY_NECK,
    BACKPACK,
    LEFT_HANDBAG,
    ETC_WEAPON,
    ACCESORY_FINGER,
    SHORT_SWORD,
    RAPIER,
    STRINGS,
    BOOK,
    DUALGUN,
    RIFLE,
    THROW,
    CARD,
    ROPE,
    SOCKS,
    BULLET,
    ARROW,
    JOINT_SYMBOL,
    BACK_DEMON,
    PET,
    RIDE_PET,
    RIDE_PET_ROBOT,
    RIDE_PARTNER,
    PET_NEKOMATA,
    PARTS_HEAD,
    PARTS_BODY,
    PARTS_LEG,
    PARTS_BACK,
    PARTS_BLOW,
    PARTS_SLASH,
    PARTS_STAB,
    PARTS_LONGRANGE,
    DEMIC_CHIP,
    SETPARTS_BLOW,
    FURNITURE,
    FREESCROLL,
    SKETCHBOOK,
    TREASURE_BOX,
    CONTAINER,
    TIMBER_BOX,
    ROBOT_GROW_ATKHIT,
    ROBOT_GROW_MAGSKLHIT,
    ROBOT_GROW_ATKDAM,
    ROBOT_GROW_MAGSKLDAM,
    ROBOT_GROW_CRIHIT,
    ROBOT_GROW_MEAL,
    MONEY,
    STAMP,
    ITDGN_CREATE,
    FG_GARDEN_MODELHOUSE,
    FG_ROOM_WALL,
    FG_ROOM_FLOOR,
    FG_GARDEN_FLOOR,
    FG_FLYING_SAIL,
    FG_SEED,
    FF_CASTLE,
    FF_BOOTH,
    FF_ATTRACTION_UNIT,
    EXGUN,
    FF_BODY,
    FF_FLOOR,
    FACECHANGE,
    EXEMOTION,
    EXSWORD,
    UNION_COSTUME,
    UNION_WEAPON,
    SETPARTS_STAB,
    EFFECT,
    SETPARTS_SLASH,
    PARTNER,
    FF_ROOM_FLOOR,
    FF_ROOM_WALL,
    UNION_ACTCUBE,
    UNION_FOOD,
    ANOTHER_PIECE,
    SETPARTS_LONGRANGE,
);

/// Target and active type names: only parsed, so a row with a bad value is dropped.
const TARGET_TYPE: &[&str] = &["NONE", "SELF", "ONE", "COORDINATES", "CIRCLE", "NOE"];
const ACTIVE_TYPE: &[&str] = &["NONE", "CIRCLE", "ONE", "WALL", "DOUGHNUT"];

impl ItemType {
    /// A name, a comma list of names OR-ed together, or a number; `None` for values that have no variant.
    pub fn parse(s: &str) -> Option<ItemType> {
        let v = enum_parse(s, Self::NAMES)?;
        Self::ALL.get(usize::try_from(v).ok()?).copied()
    }

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    /// Whether this type is equipment.
    pub fn is_equipment(self) -> bool {
        use ItemType::*;
        (ACCESORY_HEAD as u8..=PET_NEKOMATA as u8).contains(&(self as u8))
            || matches!(self, EXSWORD | EXGUN | EFFECT | PARTNER | RIDE_PARTNER)
    }

    /// Whether this type is a part.
    pub fn is_parts(self) -> bool {
        (ItemType::PARTS_HEAD as u8..=ItemType::PARTS_LONGRANGE as u8).contains(&(self as u8))
    }

    /// Whether this type is a weapon.
    pub fn is_weapon(self) -> bool {
        use ItemType::*;
        matches!(
            self,
            AXE | BOOK
                | HAMMER
                | HANDBAG
                | RAPIER
                | SHORT_SWORD
                | SPEAR
                | STAFF
                | SWORD
                | ROPE
                | BOW
                | DUALGUN
                | GUN
                | RIFLE
                | CARD
                | THROW
                | CLAW
                | STRINGS
                | ETC_WEAPON
        )
    }

    /// Whether this weapon type needs ammo.
    pub fn need_ammo(self) -> bool {
        matches!(
            self,
            ItemType::BOW | ItemType::DUALGUN | ItemType::GUN | ItemType::RIFLE
        )
    }

    /// Whether this type is ammo.
    pub fn is_ammo(self) -> bool {
        matches!(self, ItemType::ARROW | ItemType::BULLET)
    }

    /// Whether this type is armor.
    pub fn is_armor(self) -> bool {
        use ItemType::*;
        matches!(
            self,
            ONEPIECE | COSTUME | BODYSUIT | WEDDING | OVERALLS | ARMOR_UPPER
        )
    }

    /// Whether this type is a pet.
    pub fn is_pet(self) -> bool {
        use ItemType::*;
        matches!(
            self,
            PET | PET_NEKOMATA | RIDE_PET | RIDE_PET_ROBOT | PARTNER | RIDE_PARTNER
        )
    }

    /// Whether this type is a partner.
    pub fn is_partner(self) -> bool {
        matches!(self, ItemType::PARTNER | ItemType::RIDE_PARTNER)
    }

    /// Physical attack type of this weapon type.
    pub fn attack_type(self) -> AttackType {
        use ItemType::*;
        match self {
            SWORD | CARD | SHORT_SWORD | PARTS_SLASH => AttackType::Slash,
            RIFLE | CLAW | BOW | GUN | DUALGUN | SPEAR | ARROW | RAPIER | THROW | PARTS_STAB
            | PARTS_LONGRANGE => AttackType::Stab,
            _ => AttackType::Blow,
        }
    }

    /// Partner equip slot: weapon 0, costume 1.
    pub fn partner_equip_slot(self) -> Option<u8> {
        match self {
            ItemType::UNION_WEAPON => Some(0),
            ItemType::UNION_COSTUME => Some(1),
            _ => None,
        }
    }
}

/// `S_CHAR_EQUIP` leaves the slot empty for these when the picture id != 0.
pub fn hidden_in_char_equip(t: ItemType) -> bool {
    matches!(
        t,
        ItemType::PET_NEKOMATA | ItemType::PARTNER | ItemType::RIDE_PARTNER
    )
}

/// The 52 job keys of the equip-job columns: NOVICE, the 36 tree jobs (`i/3*10 + i%3*2 + 1`), the 12
/// `*7` jobs, JOKER, BREEDER, GARDNER. Bit `i` of [`ItemData::possible_job`] is key `i`.
const JOB_KEYS: [u16; 52] = {
    let mut k = [0u16; 52];
    let mut i = 0;
    while i < 36 {
        k[1 + i] = (i / 3 * 10 + i % 3 * 2 + 1) as u16;
        i += 1;
    }
    let mut j = 0;
    while j < 12 {
        k[37 + j] = (j * 10 + 7) as u16;
        j += 1;
    }
    k[49] = 120;
    k[50] = 1041;
    k[51] = 1042;
    k
};

fn job_bit(job: u16) -> Option<u64> {
    JOB_KEYS.iter().position(|&k| k == job).map(|i| 1 << i)
}

/// Base data of one item, in column order. Stats are base values; an `Item` adds its own deltas on top.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItemData {
    pub id: u32,
    pub image_id: u32,
    pub icon_id: u32,
    pub name: String,
    pub item_type: ItemType,
    pub price: u32,
    pub weight: u32,
    pub volume: u32,
    /// read only by the payload/volume calculation
    pub equip_volume: u32,
    /// parsed as i32 and stored as u32: `-1` is `0xFFFF_FFFF`
    pub repair_item: u32,
    pub events: u32,
    pub dye: bool,
    /// stackable
    pub stock: bool,
    pub double_hand: bool,
    pub usable: bool,
    pub durability: u16,
    /// `PcJob::NONE` when the column is `0`, else `column + 1000`
    pub joint_job: PcJob,
    pub current_slot: u8,
    pub max_slot: u8,
    pub event_id: u32,
    pub effect_id: u32,
    pub activate_skill: u16,
    pub possible_skill: u16,
    pub passive_skill: u16,
    pub possession_skill: u16,
    pub possession_passive_skill: u16,
    pub range: u8,
    pub duration: u32,
    pub is_rate: bool,
    pub cast: u32,
    pub delay: u32,
    pub hp: i16,
    pub mp: i16,
    pub sp: i16,
    pub weight_up: i16,
    pub volume_up: i16,
    pub speed_up: i16,
    pub str: i16,
    pub mag: i16,
    pub vit: i16,
    pub dex: i16,
    pub agi: i16,
    pub int: i16,
    pub luk: i16,
    pub cha: i16,
    pub atk1: i16,
    pub atk2: i16,
    pub atk3: i16,
    pub matk: i16,
    pub def: i16,
    pub mdef: i16,
    pub hit_melee: i16,
    pub hit_ranged: i16,
    pub hit_magic: i16,
    pub avoid_melee: i16,
    pub avoid_ranged: i16,
    pub avoid_magic: i16,
    pub hit_critical: i16,
    pub avoid_critical: i16,
    pub hp_recover: i16,
    pub mp_recover: i16,
    /// always 0 from the CSV; only `partner_equip.csv` patches set it
    pub sp_recover: i16,
    pub element: ElementArray<i16>,
    /// `AbnormalStatus` Poison..Stun; SkillForbid has no column
    pub abnormal: [i16; 9],
    /// by `PcRace` Emil..Dem
    pub race: [bool; 4],
    /// by `PcGender` Male, Female
    pub gender: [bool; 2],
    pub possible_lv: u8,
    pub possible_rebirth: bool,
    pub possible_str: u16,
    pub possible_mag: u16,
    pub possible_vit: u16,
    pub possible_dex: u16,
    pub possible_agi: u16,
    pub possible_int: u16,
    /// bit i = job `JOB_KEYS[i]`; read it through [`ItemData::can_equip_job`]
    pub possible_job: u64,
    pub marionette_id: u32,
    pub pet_id: u32,
    pub hand_motion: u16,
    pub hand_motion2: u8,
    pub no_trade: bool,
    pub world_recycle_point: u32,
    /// the item's addition; `None` = the default addition (no bonuses)
    pub addition: Option<Arc<ItemAddition>>,
    // Unused columns (description, possession weight, enhancement item, receipt, color, target, active type, effect
    // range, luk/cha/country requirements) are validated only, so a bad value still drops the row.
}

/// Empty item data, what [`ItemDb::base`] returns for an unknown id.
pub static EMPTY: ItemData = ItemData {
    id: 0,
    image_id: 0,
    icon_id: 0,
    name: String::new(),
    item_type: ItemType::NONE,
    price: 0,
    weight: 0,
    volume: 0,
    equip_volume: 0,
    repair_item: 0,
    events: 0,
    dye: false,
    stock: false,
    double_hand: false,
    usable: false,
    durability: 0,
    joint_job: PcJob::NOVICE,
    current_slot: 0,
    max_slot: 0,
    event_id: 0,
    effect_id: 0,
    activate_skill: 0,
    possible_skill: 0,
    passive_skill: 0,
    possession_skill: 0,
    possession_passive_skill: 0,
    range: 0,
    duration: 0,
    is_rate: false,
    cast: 0,
    delay: 0,
    hp: 0,
    mp: 0,
    sp: 0,
    weight_up: 0,
    volume_up: 0,
    speed_up: 0,
    str: 0,
    mag: 0,
    vit: 0,
    dex: 0,
    agi: 0,
    int: 0,
    luk: 0,
    cha: 0,
    atk1: 0,
    atk2: 0,
    atk3: 0,
    matk: 0,
    def: 0,
    mdef: 0,
    hit_melee: 0,
    hit_ranged: 0,
    hit_magic: 0,
    avoid_melee: 0,
    avoid_ranged: 0,
    avoid_magic: 0,
    hit_critical: 0,
    avoid_critical: 0,
    hp_recover: 0,
    mp_recover: 0,
    sp_recover: 0,
    element: ElementArray([0; 7]),
    abnormal: [0; 9],
    race: [false; 4],
    gender: [false; 2],
    possible_lv: 0,
    possible_rebirth: false,
    possible_str: 0,
    possible_mag: 0,
    possible_vit: 0,
    possible_dex: 0,
    possible_agi: 0,
    possible_int: 0,
    possible_job: 0,
    marionette_id: 0,
    pet_id: 0,
    hand_motion: 0,
    hand_motion2: 0,
    no_trade: false,
    world_recycle_point: 0,
    addition: None,
};

impl ItemData {
    /// Whether `job` may equip this; false for jobs outside the 52 keys.
    pub fn can_equip_job(&self, job: PcJob) -> bool {
        job_bit(job.0).is_some_and(|b| self.possible_job & b != 0)
    }

    /// Whether `race` may equip this; `PcRace::None` is false.
    pub fn can_equip_race(&self, race: PcRace) -> bool {
        self.race.get(race as usize).copied().unwrap_or(false)
    }

    /// Whether `gender` may equip this; `PcGender::None` is false.
    pub fn can_equip_gender(&self, gender: PcGender) -> bool {
        self.gender.get(gender as usize).copied().unwrap_or(false)
    }

    /// Equip slots in priority order: callers use `[0]` and put dummies into `[1..]`.
    pub fn equip_slots(&self) -> &'static [EquipSlot] {
        use EquipSlot as S;
        use ItemType::*;
        match self.item_type {
            ACCESORY_HEAD => &[S::HeadAcce, S::Head],
            PARTS_HEAD | HELM => &[S::Head],
            ACCESORY_FACE => &[S::FaceAcce],
            FULLFACE => &[S::Head, S::Face, S::HeadAcce, S::FaceAcce],
            ACCESORY_NECK | JOINT_SYMBOL => &[S::ChestAcce],
            PARTS_BODY | ARMOR_UPPER => &[S::UpperBody],
            OVERALLS | ONEPIECE => &[S::UpperBody, S::LowerBody],
            PARTS_LEG | SLACKS | ARMOR_LOWER => &[S::LowerBody],
            SOCKS => &[S::Socks],
            SHOES | BOOTS | HALFBOOTS => &[S::Shoes],
            LONGBOOTS => &[S::Shoes, S::LowerBody],
            PARTS_LONGRANGE | PARTS_SLASH | PARTS_STAB | PARTS_BLOW | BOOK | STAFF | SWORD
            | AXE | SPEAR | RAPIER | CARD | HANDBAG | SHORT_SWORD | ETC_WEAPON | THROW | ROPE
            | HAMMER => {
                if self.double_hand {
                    &[S::RightHand, S::LeftHand]
                } else {
                    &[S::RightHand]
                }
            }
            BOW | GUN | RIFLE | DUALGUN => &[S::RightHand],
            CLAW | STRINGS => &[S::RightHand, S::LeftHand],
            ACCESORY_FINGER | SHIELD | LEFT_HANDBAG | BULLET | ARROW => &[S::LeftHand],
            PARTS_BACK | BACKPACK | BACK_DEMON => &[S::Back],
            PET_NEKOMATA | PET | RIDE_PET | PARTNER | RIDE_PARTNER | RIDE_PET_ROBOT => &[S::Pet],
            EFFECT => &[S::Effect],
            EXSWORD | EXGUN => &[S::RightHand, S::Shoes, S::LowerBody],
            WEDDING => &[
                S::RightHand,
                S::LeftHand,
                S::UpperBody,
                S::LowerBody,
                S::Pet,
            ],
            BODYSUIT | FACEBODYSUIT => &[S::UpperBody, S::LowerBody, S::Shoes, S::Socks],
            COSTUME => &[
                S::UpperBody,
                S::HeadAcce,
                S::Head,
                S::Face,
                S::FaceAcce,
                S::LowerBody,
                S::Shoes,
                S::Socks,
            ],
            EQ_ALLSLOT => &[
                S::UpperBody,
                S::Head,
                S::Face,
                S::FaceAcce,
                S::ChestAcce,
                S::RightHand,
                S::LeftHand,
                S::Back,
                S::LowerBody,
                S::Shoes,
                S::Socks,
                S::Pet,
            ],
            _ => &[],
        }
    }
}

/// Rows are read up to field 170, so shorter rows are dropped.
const MIN_FIELDS: usize = 171;

/// One item row: every strictly parsed column must parse or the row is dropped; lenient columns (event id and
/// similar) never drop it.
fn parse_row(f: &[&str], additions: &ItemAdditionDb) -> Result<ItemData, String> {
    if f.len() < MIN_FIELDS {
        return Err(format!("{} fields, need {MIN_FIELDS}", f.len()));
    }
    let b = |i: usize| f[i] == "1"; // "1" is true, anything else false
    let float = |i: usize| {
        parse_f32(f[i])
            .map(|v| v as u32)
            .ok_or_else(|| format!("col {i}: bad float {:?}", f[i]))
    };
    let num_i = |i: usize| num::<i32>(f, i);
    let id = num(f, 0)?;
    // an out-of-range number (e.g. "200") is accepted as `NONE`; no data row has one, and `NONE` behaves the same for
    // every reader
    let item_type = ItemType::parse(f[5])
        .or_else(|| enum_parse(f[5], ItemType::NAMES).map(|_| ItemType::NONE))
        .ok_or_else(|| format!("col 5: bad item type {:?}", f[5]))?;
    let mut d = ItemData {
        id,
        image_id: num(f, 1)?,
        icon_id: num(f, 2)?,
        name: f[3].to_owned(),
        item_type,
        price: num(f, 6)?,
        weight: float(7)?,
        volume: float(8)?,
        equip_volume: num(f, 9)?,
        ..ItemData::default()
    };
    if f[10] != "-1" {
        num::<u32>(f, 10)?;
    }
    d.repair_item = num_i(11)? as u32;
    num_i(12)?;
    d.events = num(f, 14)?;
    d.dye = b(16);
    d.stock = b(17);
    d.double_hand = b(18);
    d.usable = b(19);
    num::<u8>(f, 20)?;
    d.durability = num(f, 21)?;
    d.joint_job = if f[22] == "0" {
        PcJob::NONE
    } else {
        PcJob(num_i(22)?.wrapping_add(1000) as u16)
    };
    d.current_slot = num(f, 23)?;
    d.max_slot = num(f, 24)?;
    d.event_id = parse_int(f[25]).unwrap_or_default();
    d.effect_id = parse_int(f[26]).unwrap_or_default();
    d.activate_skill = num(f, 27)?;
    d.possible_skill = num(f, 28)?;
    d.passive_skill = num(f, 29)?;
    d.possession_skill = parse_int(f[30]).unwrap_or_default();
    d.possession_passive_skill = parse_int(f[31]).unwrap_or_default();
    enum_parse(f[32], TARGET_TYPE).ok_or("col 32: bad TargetType")?;
    enum_parse(f[33], ACTIVE_TYPE).ok_or("col 33: bad ActiveType")?;
    d.range = num_i(34)? as u8;
    d.duration = num(f, 35)?;
    num::<u8>(f, 36)?;
    d.is_rate = b(37);
    d.cast = num(f, 38)?;
    d.delay = num(f, 39)?;
    let mut s = [0i16; 30];
    for (k, v) in s.iter_mut().enumerate() {
        // avoid_magic accepts "." and leaves 0
        if !(k == 25 && f[40 + k] == ".") {
            *v = num(f, 40 + k)?;
        }
    }
    [
        d.hp,
        d.mp,
        d.sp,
        d.weight_up,
        d.volume_up,
        d.speed_up,
        d.str,
        d.mag,
        d.vit,
        d.dex,
        d.agi,
        d.int,
        d.luk,
        d.cha,
        d.atk1,
        d.atk2,
        d.atk3,
        d.matk,
        d.def,
        d.mdef,
        d.hit_melee,
        d.hit_ranged,
        d.hit_magic,
        d.avoid_melee,
        d.avoid_ranged,
        d.avoid_magic,
        d.hit_critical,
        d.avoid_critical,
        d.hp_recover,
        d.mp_recover,
    ] = s;
    for (k, v) in d.element.0.iter_mut().enumerate() {
        *v = num(f, 70 + k)?;
    }
    for (k, v) in d.abnormal.iter_mut().enumerate() {
        *v = num(f, 77 + k)?;
    }
    d.race = std::array::from_fn(|k| b(86 + k));
    d.gender = std::array::from_fn(|k| b(90 + k));
    d.possible_lv = num(f, 92)?;
    d.possible_rebirth = b(93);
    d.possible_str = num(f, 94)?;
    d.possible_mag = num(f, 95)?;
    d.possible_vit = num(f, 96)?;
    d.possible_dex = num(f, 97)?;
    d.possible_agi = num(f, 98)?;
    d.possible_int = num(f, 99)?;
    num::<u16>(f, 100)?;
    num::<u16>(f, 101)?;
    let mut jobs = 0u64;
    let mut set = |job: usize, on: bool| {
        if on {
            jobs |= job_bit(job as u16).unwrap_or(0);
        }
    };
    set(0, b(102));
    for i in 0..36 {
        // a true advanced job also enables its tree's base job
        set(i / 3 * 10 + i % 3 * 2 + 1, b(103 + i));
        set(i / 3 * 10 + 1, b(103 + i));
    }
    for i in 0..12 {
        set(i * 10 + 7, b(139 + i));
    }
    set(120, b(151));
    set(1041, b(160));
    set(1042, b(161));
    d.possible_job = jobs;
    d.marionette_id = num(f, 167)?;
    d.pet_id = num(f, 168)?;
    d.hand_motion = num(f, 169)?;
    d.hand_motion2 = num(f, 170)?;
    if f.len() > 177 {
        d.no_trade = num_i(177)? > 0;
    }
    if f.len() > 179 {
        d.world_recycle_point = num(f, 179)?;
    }
    d.addition = additions.get(id);
    Ok(d)
}

/// Unknown item ids fall back to this id.
pub const DUMMY_ITEM_ID: u32 = 10_000_000;

/// Item data over every `item*.csv` (first id wins, file order).
#[derive(Debug, Default, Clone)]
pub struct ItemDb {
    items: Table<u32, ItemData>,
    /// Accepted rows including duplicate ids.
    rows: usize,
}

impl ItemDb {
    /// Login server entry: every `item*.csv` in the `DB` directory `dir`, without additions (none ship).
    pub fn load(dir: &Path, encoding: &'static Encoding) -> io::Result<ItemDb> {
        let root = DataRoot::new(dir);
        let mut db = ItemDb::default();
        for file in root.search(".", "item*.csv", false)? {
            db.add_file(&root, &file, encoding, &ItemAdditionDb::default())?;
        }
        tracing::info!("loaded {} items ({} rows)", db.items.len(), db.rows);
        Ok(db)
    }

    /// One `item*.csv`; `item_transform.csv` is skipped.
    pub(super) fn add_file(
        &mut self,
        root: &DataRoot,
        file: &str,
        encoding: &'static Encoding,
        additions: &ItemAdditionDb,
    ) -> io::Result<Option<LoadStat>> {
        let name = file.rsplit('/').next().unwrap_or(file);
        if name.eq_ignore_ascii_case("item_transform.csv") {
            return Ok(None);
        }
        let bytes = root.read(file)?;
        let text = text::decode_text(&bytes, encoding);
        Ok(Some(self.add_csv(file, &text, additions)))
    }

    /// One file of trimmed rows ([`f_rows`]).
    pub fn add_csv(&mut self, file: &str, text: &str, additions: &ItemAdditionDb) -> LoadStat {
        let items = &mut self.items;
        let stat = f_rows(file, text, |f| {
            let d = parse_row(f, additions)?;
            Ok(items.insert(d.id, d, Dup::FirstWins))
        });
        self.rows += (stat.rows - stat.errors) as usize;
        stat
    }

    pub fn get(&self, id: u32) -> Option<&ItemData> {
        self.items.get(&id)
    }

    /// Unknown ids become item 10000000; if that is missing too, [`EMPTY`] (`item::load` refuses to start without
    /// it).
    pub fn get_or_dummy(&self, id: u32) -> &ItemData {
        self.get(id)
            .or_else(|| self.get(DUMMY_ITEM_ID))
            .unwrap_or(&EMPTY)
    }

    /// Uncached, [`EMPTY`] for an unknown id.
    pub fn base(&self, id: u32) -> &ItemData {
        self.get(id).unwrap_or(&EMPTY)
    }

    /// A fresh item of `id`. An unknown id yields the dummy item 10000000 itself (the client shows "Unknown").
    pub fn new_item(&self, id: u32, identified: bool) -> Item {
        if !self.items.contains_key(&id) {
            tracing::warn!("Item:{id} not found! Creating dummy Item.");
        }
        let base = self.get_or_dummy(id);
        Item {
            id: base.id,
            stack: 1,
            durability: base.durability,
            max_durability: base.durability,
            identified: u8::from(identified),
            rental_time: DEFAULT_RENTAL_TIME,
            ..Item::default()
        }
    }

    /// Patching during `GameData::load` only.
    pub(super) fn get_mut(&mut self, id: u32) -> Option<&mut ItemData> {
        self.items.get_mut(&id)
    }

    /// Rows in load order.
    pub fn iter(&self) -> impl Iterator<Item = &ItemData> {
        self.items.iter()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn rows(&self) -> usize {
        self.rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 171-field row: the given leading fields, then "0" padding.
    fn row(lead: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = lead.iter().map(|s| s.to_string()).collect();
        v.resize(MIN_FIELDS, "0".into());
        v
    }

    fn db_from(text: &str) -> ItemDb {
        let mut db = ItemDb::default();
        db.add_csv("t.csv", text, &ItemAdditionDb::default());
        db
    }

    fn parse(f: &[String]) -> Result<ItemData, String> {
        let f: Vec<&str> = f.iter().map(String::as_str).collect();
        parse_row(&f, &ItemAdditionDb::default())
    }

    #[test]
    fn item_type_values_and_parse() {
        assert_eq!(ItemType::ALL.len(), 126);
        assert_eq!(ItemType::USE as u8, 3);
        assert_eq!(ItemType::SWORD as u8, 36);
        assert_eq!(ItemType::RIDE_PARTNER as u8, 72);
        assert_eq!(ItemType::PET_NEKOMATA as u8, 73);
        assert_eq!(ItemType::PARTNER as u8, 119);
        assert_eq!(ItemType::SETPARTS_LONGRANGE as u8, 125);
        assert_eq!(ItemType::parse("SWORD"), Some(ItemType::SWORD));
        assert_eq!(ItemType::parse("36"), Some(ItemType::SWORD));
        assert_eq!(ItemType::parse("sword"), None); // case-sensitive
        assert_eq!(ItemType::parse("126"), None);
        assert_eq!(ItemType::parse("-1"), None);
        assert_eq!(ItemType::parse("USE,SWORD"), Some(ItemType::BOW)); // 3 | 36 = 39
        assert_eq!(ItemType::PARTNER.name(), "PARTNER");
    }

    #[test]
    fn enum_parse_as_expected() {
        // ordinals: USE = 3, SWORD = 36, 0b000011 | 0b100100 = 39 = BOW (SWORD 36, AXE, SPEAR, BOW).
        assert_eq!(enum_parse(" USE , SWORD ", ItemType::NAMES), Some(39));
        assert_eq!(enum_parse("+200", ItemType::NAMES), Some(200)); // int, any value
        assert_eq!(enum_parse("-1", ItemType::NAMES), Some(-1));
        assert_eq!(enum_parse("USE,", ItemType::NAMES), None); // empty name
        assert_eq!(enum_parse("3,USE", ItemType::NAMES), None); // numeric path takes the whole string
        assert_eq!(enum_parse("NOE", TARGET_TYPE), Some(5));
        assert_eq!(enum_parse("DOUGHNUT", ACTIVE_TYPE), Some(4));
    }

    #[test]
    fn hidden_types() {
        assert!(hidden_in_char_equip(ItemType::PET_NEKOMATA));
        assert!(hidden_in_char_equip(ItemType::PARTNER));
        assert!(hidden_in_char_equip(ItemType::RIDE_PARTNER));
        assert!(!hidden_in_char_equip(ItemType::PET));
    }

    #[test]
    fn out_of_range_item_type_kept_as_none() {
        // "200" parses as a number, so the row is accepted.
        let d = parse(&row(&["1", "0", "0", "n", "x", "200"])).unwrap();
        assert_eq!(d.item_type, ItemType::NONE);
    }

    #[test]
    fn column_rules() {
        let mut f = row(&["1"]);
        f[32] = "SELF".into();
        f[33] = "WALL".into();
        f[10] = "-1".into(); // possession weight "-1" is not parsed
        f[65] = ".".into(); // avoid_magic "." is not parsed
        f[25] = "x".into(); // event id is lenient and never drops the row
        assert!(parse(&f).is_ok());
        for (c, bad) in [
            (33, "BOGUS"),
            (6, "abc"),
            (21, "70000"),
            (12, "x"),
            (101, "-1"),
            (66, "."),
            (7, "inf"),
        ] {
            let mut g = f.clone();
            g[c] = bad.into();
            assert!(parse(&g).is_err(), "col {c} = {bad}");
        }
        f.resize(180, "0".into());
        f[177] = "x".into(); // a bad no-trade value drops the row
        assert!(parse(&f).is_err());
        f[177] = "1".into();
        f[179] = "-5".into();
        assert!(parse(&f).is_err());
        f[179] = "7".into();
        let d = parse(&f).unwrap();
        assert!(d.no_trade);
        assert_eq!(d.world_recycle_point, 7);
    }

    #[test]
    fn jobs_and_joint_job() {
        let mut f = row(&["1"]);
        f[22] = "41".into();
        f[104] = "1".into(); // i = 1: BLADEMASTER 3, which also enables SWORDMAN 1
        f[140] = "1".into(); // j = 1: 17
        f[161] = "1".into(); // GARDNER
        let d = parse(&f).unwrap();
        assert_eq!(d.joint_job, PcJob::BREEDER);
        let on: Vec<u16> = JOB_KEYS
            .iter()
            .copied()
            .filter(|&j| d.can_equip_job(PcJob(j)))
            .collect();
        assert_eq!(on, [1, 3, 17, 1042]);
        assert!(!d.can_equip_job(PcJob::NONE));
        assert_eq!(parse(&row(&["1"])).unwrap().joint_job, PcJob::NONE);
    }

    #[test]
    fn row_rules() {
        let mut lines = vec![
            "#id,header".to_string(),
            "".to_string(),
            "lonely".to_string(),                              // < 2 fields
            row(&["1#", "0", "0", "x", "x", "USE"]).join(","), // '#' anywhere in field 0
            row(&["", "0", "0", "x", "x", "USE"]).join(","), // empty field 0: skipped before the ""->"0" step
            row(&[" 5 ", "0", "0", "\"Quoted, name\"", "x", " SWORD "]).join(","), // trimmed
            row(&["6", "0", "0", "a", "x", "NOPE"]).join(","), // bad item type: dropped
            row(&["7", "0", "0", "a", "x", "USE"])[..20].join(","), // too few fields: dropped
            row(&["5", "0", "0", "second", "x", "USE"]).join(","), // duplicate: first wins
            row(&["8", "0", "0", "bad price", "x", "USE", "abc"]).join(","), // bad price: dropped
        ];
        let mut f = row(&["9", "0", "0", "", "x", "3"]);
        f[17] = "1".into();
        f[21] = "10".into();
        lines.push(f.join(","));
        let mut db = ItemDb::default();
        let stat = db.add_csv("t.csv", &lines.join("\r\n"), &ItemAdditionDb::default());
        assert_eq!((stat.rows, stat.keys, stat.dups, stat.errors), (6, 2, 1, 3));
        assert_eq!(db.rows(), 3); // ids 5, 5 (dup), 9
        assert_eq!(db.len(), 2);
        assert!(db.get(0).is_none());
        let five = db.get(5).unwrap();
        assert_eq!(
            (five.name.as_str(), five.item_type),
            ("Quoted, name", ItemType::SWORD)
        );
        let nine = db.get(9).unwrap();
        assert_eq!(
            (
                nine.name.as_str(),
                nine.item_type,
                nine.stock,
                nine.durability
            ),
            ("0", ItemType::USE, true, 10)
        );
    }

    #[test]
    fn dummy_fallback() {
        let db = db_from(&row(&["10000000", "0", "10000000", "Unknown", "x", "NONE"]).join(","));
        assert_eq!(db.get_or_dummy(42).id, DUMMY_ITEM_ID);
        assert_eq!(ItemDb::default().get_or_dummy(42), &EMPTY);
        assert_eq!(db.base(42), &EMPTY);
    }

    #[test]
    fn load_dir_sorted_lossy_skips_transform() {
        let dir = std::env::temp_dir().join(format!("lumeris-item-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // item2.csv sorts after item.csv, so item.csv's id 1 wins.
        std::fs::write(
            dir.join("item2.csv"),
            row(&["1", "0", "0", "late", "x", "USE"]).join(","),
        )
        .unwrap();
        let mut bad = row(&["1", "0", "0", "early", "x", "SWORD"])
            .join(",")
            .into_bytes();
        bad.splice(7..7, [0xFF]); // invalid UTF-8 inside the name
        std::fs::write(dir.join("item.csv"), bad).unwrap();
        std::fs::write(
            dir.join("item_transform.csv"),
            row(&["2", "0", "0", "t", "x", "USE"]).join(","),
        )
        .unwrap();
        std::fs::write(
            dir.join("item.csv.bak"),
            row(&["3", "0", "0", "b", "x", "USE"]).join(","),
        )
        .unwrap();
        let db = ItemDb::load(&dir, encoding_rs::UTF_8).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(db.len(), 1);
        let it = db.get(1).unwrap();
        assert_eq!(
            (it.name.as_str(), it.item_type),
            ("e\u{FFFD}arly", ItemType::SWORD)
        );
    }
}
