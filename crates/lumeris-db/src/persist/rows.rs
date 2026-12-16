//! Plain rows moved by `pg/*`. No game-data lookups: ids inside the rows are raw and not validated;
//! hydration filters them.
//!
//! Structs whose field names are their column names are declared through `*_cols!` macros so the
//! `pg` layer can generate its column lists and binds from the same list.

use chrono::NaiveDateTime;

pub use crate::model::Account as AccountWrite;

macro_rules! def_row {
    ($(#[$m:meta])* $ty:ident { $($f:ident: $t:ty),* $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Default, Clone, PartialEq)]
        pub struct $ty { $(pub $f: $t),* }
    };
}

/// `$m! { Row { fields } }` with every column of `char` the server reads or writes. `x`/`y`/`dir` are the
/// stored u8 cell and `dir / 45`; the position conversion happens in hydration. `jexp` is written but never
/// read back (the skill row wins).
macro_rules! char_cols {
    ($m:ident) => {
        $m! {
            /// One `char` row; field names are the column names.
            CharRow {
                char_id: u32, account_id: u32, name: String, race: u8, gender: u8, job: u8,
                hairstyle: u16, haircolor: u8, wig: u16, face: u16, mapid: u32, x: u8, y: u8, dir: u8,
                lv: u8, lv1: u8, jlv1: u8, jlv2x: u8, jlv2t: u8, jlv3: u8, jointjlv: u8,
                questremaining: u16, slot: u8,
                hp: u32, max_hp: u32, mp: u32, max_mp: u32, sp: u32, max_sp: u32,
                str: u16, dex: u16, intel: u16, vit: u16, agi: u16, mag: u16,
                statspoint: u16, skillpoint: u16, skillpoint2x: u16, skillpoint2t: u16, skillpoint3: u16,
                exstatpoint: u16, exskillpoint: u8,
                gold: i64, cexp: u64, jexp: u64, jjexp: u64, explorerexp: u64,
                save_map: u32, save_x: u8, save_y: u8, possession_target: u32,
                questid: u32, questendtime: Option<NaiveDateTime>, queststatus: u8,
                questcurrentcount1: i32, questcurrentcount2: i32, questcurrentcount3: i32,
                questresettime: NaiveDateTime,
                fame: u32, party: u32, ring: u32, golem: u32, cp: u32, ecoin: u32, ncpoint: u32, wrp: i32,
                ep: u32, eplogindate: NaiveDateTime, epgreetingdate: NaiveDateTime, epused: i16, cl: i16,
                tailstyle: u8, wingstyle: u8, wingcolor: u8, usingpaper_id: u16, title_id: u16,
                abyssfloor: i32, dualjobid: u8, pageexp: u64,
            }
        }
    };
}
pub(crate) use char_cols;
char_cols!(def_row);

/// `partner` columns. `rb`, `injured`, `custom_ai2` are 0/1 columns.
macro_rules! partner_cols {
    ($m:ident) => {
        $m! {
            /// One `partner` row; field names are the column names. `texp` = `reliabilityexp`,
            /// `tlv` = `reliability`, `perkspoints` = `perkpoint`.
            PartnerRow {
                apid: u32, pid: u32, name: String, lv: u8, tlv: u8, rb: bool, rank: u8, perkspoints: u16,
                perk0: u8, perk1: u8, perk2: u8, perk3: u8, perk4: u8, perk5: u8,
                aimode: u8, basicai1: u8, basicai2: u8,
                hp: u32, maxhp: u32, mp: u32, maxmp: u32, sp: u32, maxsp: u32,
                nextfeedtime: NaiveDateTime, exp: u64, pictid: u32, reliabilityuprate: u16, texp: u64,
                rankexp: u64, mood: u8, injured: bool, injury_start: Option<NaiveDateTime>,
                ai_slot_count: u8, custom_ai2: bool, ai_slot_count_2: u8,
            }
        }
    };
}
pub(crate) use partner_cols;
partner_cols!(def_row);

macro_rules! ff_cols {
    ($m:ident) => {
        $m! {
            /// One `ff` row (flying castle). intentional: `name` is overwritten with the ring's name on save.
            FfRow {
                ff_id: u32, ring_id: u32, name: String, content: String, level: u32, expand_point: u32,
                attraction_expand: u32, furniture_expand: u32, farm_level: u32, farm_harvest_count: u32,
            }
        }
    };
}
pub(crate) use ff_cols;
ff_cols!(def_row);

macro_rules! crop_cols {
    ($m:ident) => {
        $m! {
            /// One `crop_plot` row (a `CropPlot`). `plot_id` is reassigned on every save.
            CropPlotRow {
                plot_id: u32, ff_id: u32, planter_char_id: u32, farm_actor_id: u32, furrow: u8, slot: u8,
                seed_item_id: u32, product_item_id: u32, product_count: u16, planted_time: NaiveDateTime,
                growth_seconds: i32, stages: u8, growth_rate: i32, love_rate: i32, harvested: bool,
            }
        }
    };
}
pub(crate) use crop_cols;
crop_cols!(def_row);

macro_rules! furniture_cols {
    ($m:ident) => {
        $m! {
            /// One `ff_furniture` / `fgarden_furniture` row (`ActorFurniture`); list order is kept by `seq`.
            FurnitureRow {
                place: u8, item_id: u32, pict_id: u32, x: i16, y: i16, z: i16,
                xaxis: i16, yaxis: i16, zaxis: i16, motion: u16, name: String,
            }
        }
    };
}
pub(crate) use furniture_cols;
furniture_cols!(def_row);

macro_rules! rental_cols {
    ($m:ident) => {
        $m! {
            /// `tamairerental` row (the stat fields of `TamaireRental` are computed, not stored).
            TamaireRentalRow { char_id: u32, rentdue: NaiveDateTime, currentlender: u32, lastlender: u32 }
        }
    };
}
pub(crate) use rental_cols;
rental_cols!(def_row);

/// `skill` row for one basic job. `skills` is the decoded blob in write order.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SkillRow {
    pub jobbasic: u32,
    /// the third job level, not the current job's level
    pub joblv: u8,
    pub jobexp: u64,
    pub skillpoint: u16,
    pub skillpoint2x: u16,
    pub skillpoint2t: u16,
    pub skillpoint3: u16,
    pub skills: Vec<(u32, u8)>,
}

/// One `another_papers` entry; the skills of an `AnotherDetail` are not persisted.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PaperRow {
    pub paper_id: u32,
    pub lv: u8,
    pub value: u64,
}

/// One navi event, stored per event. Events equal to the default (state 1, display 1,
/// finished 0) are not written.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NaviRow {
    pub category_id: u32,
    pub event_id: u32,
    pub state: u8,
    pub display_steps: i32,
    pub finished_steps: i32,
}

/// One dual-job series row (`PlayerDualJobInfo`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DualJobRow {
    pub series: u8,
    pub level: u8,
    pub exp: u64,
}

/// Dual-job save input: every series row plus the skills of the current series.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DualJobSave {
    pub rows: Vec<DualJobRow>,
    pub series: u8,
    pub skills: Vec<(u32, u8)>,
}

/// One `FGarden`: `parts` = `part1..8` in `FGardenSlot` order. A garden is stored by
/// `(account_id, garden_no)`; `id` 0 = not saved yet.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FGardenRow {
    pub id: u32,
    pub garden_no: u8,
    pub parts: [u32; 8],
    pub fuel: u32,
    pub storage_cap: u16,
    /// places GARDEN 0 / ROOM 1, list order
    pub furniture: Vec<FurnitureRow>,
}

/// One `TamaireLending`; at most 4 renters are stored, extra ones are dropped.
/// `jobtype`/`baselv` are only written on create.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TamaireLendingRow {
    pub char_id: u32,
    pub jobtype: u8,
    pub baselv: u8,
    pub postdue: NaiveDateTime,
    pub comment: String,
    pub renters: Vec<u32>,
}

/// `partnerequip` row: kind 1 COSTUME, 2 WEAPON, 3 food. `item` is the encoded item record of a worn piece (None for
/// food and for rows written before it existed).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PartnerEquipRow {
    pub kind: u8,
    pub item_id: u32,
    pub count: u16,
    pub item: Option<Vec<u8>>,
}

/// A partner row plus its child tables in stored order. Unknown kinds, unknown item ids
/// and duplicate AI keys are the caller's to skip.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PartnerRecord {
    pub row: PartnerRow,
    pub equips: Vec<PartnerEquipRow>,
    /// (type 1-4, unique_id)
    pub cubes: Vec<(u8, u16)>,
    /// (type 1-8, index, value)
    pub ai: Vec<(u8, u8, u16)>,
}

/// Farm state of one castle.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FfCrops {
    /// harvested plots are not written
    pub plots: Vec<CropPlotRow>,
    /// harvest box contents: (item_id, count)
    pub harvest: Vec<(u32, i32)>,
    /// (kind, value): kind 0 a `book_registered` product id, kind 1 a `book_pages_rewarded` page
    pub book: Vec<(u8, i32)>,
}

/// Flying-castle save input. Furniture of all 5 places in list order.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FfSave {
    pub ff: FfRow,
    pub furniture: Vec<FurnitureRow>,
    pub crops: FfCrops,
}

/// Global script variables.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ServerVars {
    pub strs: std::collections::BTreeMap<String, String>,
    pub ints: std::collections::BTreeMap<String, i32>,
    pub masks: std::collections::BTreeMap<String, i32>,
    /// name → key → value
    pub dicts: std::collections::BTreeMap<String, std::collections::BTreeMap<String, i32>>,
}

pub const STAMP_GENRES: usize = 22;

/// Everything `load_char` reads for one character. Blobs other than var/skill
/// stay raw: the item codec decodes them during hydration.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct CharRecord {
    pub row: CharRow,
    /// row for `row.job`'s basic job, if any
    pub skills: Option<SkillRow>,
    pub cvar: super::VarBlob,
    pub avar: super::VarBlob,
    pub papers: Vec<PaperRow>,
    pub inventory: Option<Vec<u8>>,
    pub warehouse: Option<Vec<u8>>,
    /// (vshop_points, used_vshop_points) of the account
    pub vshop: (u32, u32),
    /// stamp mask value per genre, index = `StampGenre`
    pub stamps: [i16; STAMP_GENRES],
    pub tamaire_lending: Option<TamaireLendingRow>,
    pub tamaire_rental: Option<TamaireRentalRow>,
    /// (mob_id, state), unfiltered
    pub mob_guide: Vec<(u32, bool)>,
    pub navi: Vec<NaviRow>,
    /// every garden of the account, ordered by garden_no
    pub fgardens: Vec<FGardenRow>,
    pub dualjob: Vec<DualJobRow>,
    /// skills of `row.dualjobid`
    pub dualjob_skills: Vec<(u32, u8)>,
}

/// Which parts of a pc a save writes: `item_info` = inventory/warehouse, `full_info` = skills and
/// dual job on top of the base set. Used by `CharSave::capture`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SaveScope {
    pub item_info: bool,
    pub full_info: bool,
}

/// An owned snapshot written by `save_char` in one transaction, in a fixed step order.
/// `None` parts are not touched.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct CharSave {
    pub row: CharRow,
    pub cvar: super::VarBlob,
    /// None = leave `avar` alone
    pub avar: Option<super::VarBlob>,
    pub papers: Vec<PaperRow>,
    pub fgardens: Vec<FGardenRow>,
    pub navi: Vec<NaviRow>,
    /// (inventory, warehouse); a `None` warehouse is not written
    pub items: Option<(Vec<u8>, Option<Vec<u8>>)>,
    pub skills: Option<SkillRow>,
    pub dualjob: Option<DualJobSave>,
    pub stamps: [i16; STAMP_GENRES],
}

/// Ids assigned by `save_char`: (garden_no, fgarden_id) of every garden written.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SaveIds {
    pub fgardens: Vec<(u8, u32)>,
}
