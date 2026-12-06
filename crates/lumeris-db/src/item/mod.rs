//! Item data and the item-owned tables, runtime `Item`, `Inventory` and the blob codecs.

pub mod addition;
pub mod another;
pub mod blob;
pub mod data;
pub mod exchange;
pub mod face;
pub mod furniture;
pub mod hair;
pub mod instance;
pub mod inventory;
pub mod kuji;
pub mod release;
pub mod types;

use crate::data::csv::{factory_rows, s_lines};
use crate::data::num::parse_int;
use crate::data::{LoadCx, LoadError, LoadStat};

pub use data::{DUMMY_ITEM_ID, ItemData, ItemDb, ItemType};
pub use instance::{Item, RefineBonus};
pub use inventory::{Added, DemicPanel, Inventory, InventoryError, PlacedChip};
pub use types::{
    ContainerType, EquipSlot, InventoryAddResult, InventoryDeleteResult, SearchType, WarehousePlace,
};

/// Every item-owned table.
#[derive(Debug, Default)]
pub struct ItemTables {
    pub items: ItemDb,
    pub additions: addition::ItemAdditionDb,
    pub releases: release::ItemReleaseDb,
    pub furniture: furniture::FurnitureDb,
    pub hairs: hair::HairDb,
    pub faces: face::FaceDb,
    pub exchange_list: exchange::ItemExchangeListDb,
    pub exchanges: exchange::ExchangeDb,
    pub kuji: kuji::KujiDb,
    pub transforms: kuji::ItemTransformDb,
    pub another: another::AnotherDb,
}

/// One `partner_equip.csv` override of an `ItemData`, applied atomically per row by
/// [`ItemTables::apply_stat_patches`].
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ItemStatPatch {
    pub item_id: u32,
    pub hp: i16,
    pub mp: i16,
    pub sp: i16,
    /// atk1 = atk2 = atk3
    pub atk: i16,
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
    pub sp_recover: i16,
}

impl ItemTables {
    /// Overwrites the patched stats on the shared `ItemData`. The partner loader
    /// already refused rows for unknown items; one that still misses is skipped with a warning.
    pub fn apply_stat_patches(&mut self, patches: &[ItemStatPatch]) {
        for p in patches {
            let Some(d) = self.items.get_mut(p.item_id) else {
                tracing::warn!(
                    "partner_equip: item {} not in ItemDb, patch skipped",
                    p.item_id
                );
                continue;
            };
            (d.hp, d.mp, d.sp) = (p.hp, p.mp, p.sp);
            (d.atk1, d.atk2, d.atk3, d.matk) = (p.atk, p.atk, p.atk, p.matk);
            (d.def, d.mdef) = (p.def, p.mdef);
            (d.hit_melee, d.hit_ranged, d.hit_magic) = (p.hit_melee, p.hit_ranged, p.hit_magic);
            (d.avoid_melee, d.avoid_ranged, d.avoid_magic) =
                (p.avoid_melee, p.avoid_ranged, p.avoid_magic);
            (d.hit_critical, d.avoid_critical) = (p.hit_critical, p.avoid_critical);
            (d.hp_recover, d.mp_recover, d.sp_recover) = (p.hp_recover, p.mp_recover, p.sp_recover);
        }
    }
}

/// What inventory decoding needs from other tables; `GameData` implements it.
pub trait DecodeLookups {
    /// True when the DEMIC chip table has `chip_id`.
    fn chip_known(&self, chip_id: i16) -> bool;
}

/// Field `i`; a missing one is an error (row dropped).
fn field<'a>(f: &[&'a str], i: usize) -> Result<&'a str, String> {
    f.get(i)
        .copied()
        .ok_or_else(|| format!("missing column {i}"))
}

/// Field `i` as an integer, by the [`parse_int`] rules (white space, one sign, digits, in range).
fn num<T: TryFrom<i128>>(f: &[&str], i: usize) -> Result<T, String> {
    let s = field(f, i)?;
    parse_int(s).ok_or_else(|| format!("column {i}: bad number {s:?}"))
}

/// Counts one parsed record: `Ok(true)` new key, `Ok(false)` duplicate, `Err` dropped (logged).
fn tally(st: &mut LoadStat, line: u64, r: Result<bool, String>) {
    st.rows += 1;
    match r {
        Ok(true) => st.keys += 1,
        Ok(false) => st.dups += 1,
        Err(e) => {
            st.errors += 1;
            tracing::warn!("{}:{line}: {e}; row dropped", st.file);
        }
    }
}

/// Trimmed CSV rows: `parse` gets the trimmed fields with `""` read as `"0"`.
fn f_rows(
    file: &str,
    text: &str,
    mut parse: impl FnMut(&[&str]) -> Result<bool, String>,
) -> LoadStat {
    let mut st = LoadStat {
        file: file.to_owned(),
        ..LoadStat::default()
    };
    for row in factory_rows(text) {
        match row {
            Ok(row) => {
                let f: Vec<&str> = row.fields().collect();
                tally(&mut st, row.line, parse(&f));
            }
            Err(e) => tally(&mut st, e.line, Err(e.reason)),
        }
    }
    st
}

/// Plain line lists: each line split on `,`, no trimming, no quotes.
fn s_rows(
    file: &str,
    text: &str,
    mut parse: impl FnMut(&[&str]) -> Result<bool, String>,
) -> LoadStat {
    let mut st = LoadStat {
        file: file.to_owned(),
        ..LoadStat::default()
    };
    for (line, l) in s_lines(text, false) {
        let f: Vec<&str> = l.split(',').collect();
        tally(&mut st, u64::from(line), parse(&f));
    }
    st
}

/// Loads the item tables (Addition, item*, release, furniture, hair, face, exchange list, exchange, kuji, transform,
/// another) in server start-up order. Missing files are fatal, except `KujiList.xml`, which is optional.
pub fn load(cx: &mut LoadCx) -> Result<ItemTables, LoadError> {
    let mut t = ItemTables::default();
    for file in cx.search("DB/", "Addition*.csv", false)? {
        let text = cx.read_text(&file)?;
        cx.report.push(t.additions.parse(&file, &text));
    }
    for file in cx.search("DB/", "item*.csv", false)? {
        let stat = t
            .items
            .add_file(cx.root, &file, cx.cfg.db_encoding, &t.additions);
        if let Some(stat) = stat.map_err(|e| LoadError::io(&file, e))? {
            cx.report.push(stat);
        }
    }
    if t.items.get(DUMMY_ITEM_ID).is_none() {
        // every unknown item id resolves to the dummy item, so it must exist
        return Err(LoadError::data(
            "DB/item*.csv",
            "dummy item 10000000 missing",
        ));
    }
    macro_rules! csv {
        ($db:expr, $file:literal) => {{
            let text = cx.read_text($file)?;
            let stat = $db.parse($file, &text);
            cx.report.push(stat);
        }};
    }
    csv!(t.releases, "DB/equipment_release.csv");
    csv!(t.furniture, "DB/furniture.csv");
    csv!(t.hairs, "DB/hair_info.csv");
    csv!(t.faces, "DB/face_info.csv");
    csv!(t.exchange_list, "DB/exchange_list.csv");
    csv!(t.exchanges, "DB/exchange.csv");
    const KUJI: &str = "DB/KujiList.xml";
    if let Some(bytes) = cx.read_bytes_opt(KUJI) {
        let stat = t
            .kuji
            .parse(KUJI, &bytes)
            .map_err(|e| LoadError::data(KUJI, e))?;
        cx.report.push(stat);
    }
    // no list of items outside the kuji lists is built: nothing reads one
    csv!(t.transforms, "DB/item_transform.csv");
    csv!(t.another, "DB/another_page.csv");
    Ok(t)
}
