//! Economy and gathering tables: fish, farm, garden models, synthesis, shops, enhance, DEMIC, dual job, tamaire.
//! Furniture, exchange, transform and release tables live in `item`; fishing-spot checks live in the map data.

pub mod demic;
pub mod dualjob;
pub mod enhance;
pub mod farm;
pub mod fish;
pub mod garden;
pub mod shop;
pub mod synthese;
pub mod tamaire;

use std::fmt::Display;
use std::hash::Hash;

use crate::data::csv::{FRow, factory_rows};
use crate::data::num::parse_int;
use crate::data::xml::{parse_document, parse_xml_bytes};
use crate::data::{Dup, LoadCx, LoadError, LoadStat, Table};
use crate::item::ItemTables;

/// All econ tables; `GameData::load` fills them in manifest order through the `load_*` steps.
#[derive(Debug, Default, Clone)]
pub struct EconDb {
    pub enhance: enhance::EnhanceTable,
    pub master_enhance: enhance::MasterEnhanceMaterials,
    pub chip_models: demic::ChipModelDb,
    pub chips: demic::ChipDb,
    pub synthese: synthese::SyntheseDb,
    pub fish: fish::FishDb,
    pub fish_book: fish::FishBook,
    pub npc_shops: shop::NpcShopDb,
    pub eco_shop: shop::VShopDb,
    pub chip_shop: shop::ChipShopDb,
    pub nc_shop: shop::VShopDb,
    pub g_shop: shop::VShopDb,
    pub g_shop_action: shop::VShopDb,
    pub crops: farm::CropDb,
    pub farm_book: farm::FarmBook,
    pub dual_job: dualjob::DualJobDb,
    pub tamaire_reward: tamaire::TamaireRewardDb,
    pub tamaire_status: tamaire::TamaireStatusDb,
}

impl EconDb {
    /// Loads `enhancetable.csv` and `MasterEnhanceMaterial.csv`.
    pub fn load_enhance(&mut self, cx: &mut LoadCx) -> Result<(), LoadError> {
        self.enhance = keep(cx, enhance::parse_enhance_table(&cx.read_text(enhance::ENHANCE_FILE)?));
        self.master_enhance = keep(cx, enhance::parse_master_enhance(&cx.read_text(enhance::MASTER_FILE)?));
        Ok(())
    }

    /// Loads `demic_chip_model.csv` and `demic_chip.csv`.
    pub fn load_demic(&mut self, cx: &mut LoadCx) -> Result<(), LoadError> {
        self.chip_models = keep(cx, demic::parse_models(&cx.read_text(demic::MODEL_FILE)?));
        self.chips = keep(cx, demic::parse_chips(&cx.read_text(demic::CHIP_FILE)?, &self.chip_models));
        Ok(())
    }

    /// Loads `synthe1.csv`.
    pub fn load_synthese(&mut self, cx: &mut LoadCx) -> Result<(), LoadError> {
        self.synthese = keep(cx, synthese::parse_synthese(&cx.read_text(synthese::FILE)?));
        Ok(())
    }

    /// Loads `FishList.xml` and `FishBook.xml`; both are optional and any failure leaves an empty table.
    pub fn load_fish(&mut self, cx: &mut LoadCx) -> Result<(), LoadError> {
        self.fish = xml_opt(cx, fish::FISH_FILE, fish::parse_fish_list);
        self.fish_book = xml_opt(cx, fish::BOOK_FILE, fish::parse_fish_book);
        Ok(())
    }

    /// Loads the NPC, ECO, chip, NC, G and G-action shop files (all optional, see [`xml_opt`]).
    pub fn load_shops(&mut self, cx: &mut LoadCx, items: &ItemTables) -> Result<(), LoadError> {
        let vshop = |cx: &mut LoadCx, file| xml_opt(cx, file, |s| shop::parse_vshop(s, file));
        self.npc_shops = xml_opt(cx, shop::NPC_SHOP_FILE, |s| shop::parse_npc_shops(s, &items.items));
        self.eco_shop = vshop(cx, shop::ECO_SHOP_FILE);
        self.chip_shop = xml_opt(cx, shop::CHIP_SHOP_FILE, shop::parse_chip_shop);
        self.nc_shop = vshop(cx, shop::NC_SHOP_FILE);
        self.g_shop = vshop(cx, shop::G_SHOP_FILE);
        self.g_shop_action = vshop(cx, shop::G_SHOP_ACTION_FILE);
        Ok(())
    }

    /// Loads `fcastle_seed.csv` and `fcastle_farm_book.csv` (optional; the book is parsed once and feeds both the crop
    /// table and the farm book).
    pub fn load_farm(&mut self, cx: &mut LoadCx) -> Result<(), LoadError> {
        let seeds = cx.read_text_opt(farm::SEED_FILE);
        let book = cx.read_text_opt(farm::BOOK_FILE);
        let (crops, book, stats) = farm::parse_farm(seeds.as_deref(), book.as_deref());
        self.crops = crops;
        self.farm_book = book;
        for st in stats {
            cx.report.push(st);
        }
        Ok(())
    }

    /// Loads `dualjob_info.csv` and `dualjob_skill_learn.csv`.
    pub fn load_dual_job(&mut self, cx: &mut LoadCx) -> Result<(), LoadError> {
        self.dual_job.info = keep(cx, dualjob::parse_info(&cx.read_text(dualjob::INFO_FILE)?));
        self.dual_job.skills = keep(cx, dualjob::parse_skills(&cx.read_text(dualjob::SKILL_FILE)?));
        Ok(())
    }

    /// Loads `tamairereward.csv` and `soul_status_param.csv`.
    pub fn load_tamaire(&mut self, cx: &mut LoadCx) -> Result<(), LoadError> {
        self.tamaire_reward = keep(cx, tamaire::parse_reward(&cx.read_text(tamaire::REWARD_FILE)?));
        self.tamaire_status = keep(cx, tamaire::parse_status(&cx.read_text(tamaire::STATUS_FILE)?));
        Ok(())
    }
}

fn keep<T>(cx: &mut LoadCx, (t, st): (T, LoadStat)) -> T {
    cx.report.push(st);
    t
}

/// An optional XML file: missing or undecodable -> `warn!` and an empty table; loading continues.
fn xml_opt<T: Default>(cx: &mut LoadCx, file: &str, parse: impl FnOnce(&str) -> (T, LoadStat)) -> T {
    let r = match cx.read_bytes_opt(file).map(|b| parse_xml_bytes(&b)) {
        None => (T::default(), stat(file)),
        Some(Ok(text)) => parse(&text),
        Some(Err(e)) => {
            let mut st = stat(file);
            row_err(&mut st, 0, e);
            (T::default(), st)
        }
    };
    keep(cx, r)
}

/// Parses `text` as XML; a malformed document is one error and an empty table.
fn with_doc<T: Default>(text: &str, file: &str, f: impl FnOnce(roxmltree::Node, &mut LoadStat) -> T) -> (T, LoadStat) {
    let mut st = stat(file);
    match parse_document(text) {
        Ok(doc) => {
            let t = f(doc.root_element(), &mut st);
            (t, st)
        }
        Err(e) => {
            row_err(&mut st, 0, e);
            (T::default(), st)
        }
    }
}

fn stat(file: &str) -> LoadStat {
    LoadStat { file: file.to_owned(), ..LoadStat::default() }
}

/// One dropped row/element: logged and counted.
fn row_err(st: &mut LoadStat, line: impl Display, e: impl Display) {
    tracing::warn!("{}:{line}: {e}", st.file);
    st.errors += 1;
}

/// Parses column `col` as an integer of type `T`; a missing column or a bad number is a row error.
fn num<T: TryFrom<i128>>(field: Option<&str>, col: usize) -> Result<T, String> {
    let s = field.ok_or_else(|| format!("column {col} missing"))?;
    parse_int(s).ok_or_else(|| format!("column {col}: bad number {s:?}"))
}

/// [`num`] over a `split(',')` line.
fn col<T: TryFrom<i128>>(f: &[&str], i: usize) -> Result<T, String> {
    num(f.get(i).copied(), i)
}

/// Inserts a parsed row with the reader's duplicate policy, or logs the error.
fn put<K: Hash + Eq, V>(
    st: &mut LoadStat,
    t: &mut Table<K, V>,
    line: impl Display,
    r: Result<(K, V), String>,
    dup: Dup,
) {
    match r {
        Ok((k, v)) => {
            if !t.insert(k, v, dup) {
                st.dups += 1;
            }
        }
        Err(e) => row_err(st, line, e),
    }
}

/// Sets `LoadStat::keys` from the finished table.
fn keys<K, V>(st: &mut LoadStat, t: &Table<K, V>) {
    st.keys = u32::try_from(t.len()).unwrap_or(u32::MAX);
}

/// [`factory_rows`] records of `file` through `row`, first key wins.
fn parse_f<K: Hash + Eq, V>(
    text: &str,
    file: &str,
    row: impl Fn(&FRow) -> Result<(K, V), String>,
) -> (Table<K, V>, LoadStat) {
    let mut st = stat(file);
    let mut t = Table::default();
    for r in factory_rows(text) {
        match r {
            Ok(r) => {
                st.rows += 1;
                put(&mut st, &mut t, r.line, row(&r), Dup::FirstWins);
            }
            Err(e) => row_err(&mut st, e.line, e.reason),
        }
    }
    keys(&mut st, &t);
    (t, st)
}
