//! Synthesis recipes. Execution (RNG, inventory) lives in the map server.

use super::{num, parse_f};
use crate::data::{LoadStat, Table};

pub const FILE: &str = "DB/synthe1.csv";

/// One recipe slot. Empty slots are `(0, 0, 0)`; materials have `rate` 0.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ItemElement {
    pub item_id: u32,
    pub count: u16,
    pub rate: u32,
}

/// One synthesis recipe.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SyntheseInfo {
    pub id: u32,
    /// Lets the map server reject a recipe the opened synthesis window does not offer.
    pub skill_id: u16,
    pub skill_lv: u8,
    pub gold: u32,
    pub materials: [ItemElement; 4],
    pub products: [ItemElement; 8],
}

/// Synthesis recipes by id.
#[derive(Debug, Default, Clone)]
pub struct SyntheseDb {
    pub recipes: Table<u32, SyntheseInfo>,
}

impl SyntheseDb {
    pub fn get(&self, id: u32) -> Option<&SyntheseInfo> {
        self.recipes.get(&id)
    }
}

/// [`factory_rows`](crate::data::csv::factory_rows) records, first wins. A product id may carry a `:suffix`, which is
/// discarded.
pub fn parse_synthese(text: &str) -> (SyntheseDb, LoadStat) {
    let (recipes, st) = parse_f(text, FILE, |r| {
        let c = |i| r.get(i);
        let mut info = SyntheseInfo {
            id: num(c(0), 0)?,
            skill_id: num(c(5), 5)?,
            skill_lv: num(c(6), 6)?,
            gold: num(c(8), 8)?,
            ..SyntheseInfo::default()
        };
        num::<u32>(c(9), 9)?; // column 9 (required tool) is unused, but a value that is not a u32 still drops the row
        for (k, m) in info.materials.iter_mut().enumerate() {
            let i = 10 + 2 * k;
            *m = ItemElement { item_id: num(c(i), i)?, count: num(c(i + 1), i + 1)?, rate: 0 };
        }
        for (k, p) in info.products.iter_mut().enumerate() {
            let i = 18 + 3 * k;
            let id = c(i).map(|s| s.split(':').next().unwrap_or(s));
            *p = ItemElement { item_id: num(id, i)?, count: num(c(i + 1), i + 1)?, rate: num(c(i + 2), i + 2)? };
        }
        Ok((info.id, info))
    });
    (SyntheseDb { recipes }, st)
}
