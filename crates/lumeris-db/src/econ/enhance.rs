//! Enhancement tables. `equipment_release.csv` is loaded by the item module.

use super::{col, keys, put, stat};
use crate::data::csv::s_lines;
use crate::data::{Dup, LoadStat, Table};

pub const ENHANCE_FILE: &str = "DB/enhancetable.csv";
pub const MASTER_FILE: &str = "DB/MasterEnhanceMaterial.csv";

/// Rates per enhance step, keyed by `count`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EnhanceRow {
    pub count: i32,
    pub base_rate: i32,
    pub crystal: i32,
    pub enhance_crystal: i32,
    pub sp_crystal: i32,
    pub king_crystal: i32,
    pub explode_protect: i32,
    pub reset_protect: i32,
    pub okugi: i32,
    pub shinzui: i32,
    pub matsuri: i32,
    pub recycle: i32,
}

/// The enhance rate table. A step missing from the file is `None`; callers must handle it.
#[derive(Debug, Default, Clone)]
pub struct EnhanceTable {
    pub rows: Table<i32, EnhanceRow>,
}

impl EnhanceTable {
    pub fn get(&self, count: i32) -> Option<&EnhanceRow> {
        self.rows.get(&count)
    }
}

/// Line CSV; a duplicate count is counted as a dup and the first row wins.
pub fn parse_enhance_table(text: &str) -> (EnhanceTable, LoadStat) {
    let mut st = stat(ENHANCE_FILE);
    let mut t = EnhanceTable::default();
    for (n, line) in s_lines(text, false) {
        st.rows += 1;
        let f: Vec<&str> = line.split(',').collect();
        let row = (|| {
            Ok::<_, String>(EnhanceRow {
                count: col(&f, 0)?,
                base_rate: col(&f, 1)?,
                crystal: col(&f, 2)?,
                enhance_crystal: col(&f, 3)?,
                sp_crystal: col(&f, 4)?,
                king_crystal: col(&f, 5)?,
                explode_protect: col(&f, 6)?,
                reset_protect: col(&f, 7)?,
                okugi: col(&f, 8)?,
                shinzui: col(&f, 9)?,
                matsuri: col(&f, 10)?,
                recycle: col(&f, 11)?,
            })
        })();
        put(&mut st, &mut t.rows, n, row.map(|r| (r.count, r)), Dup::FirstWins);
    }
    keys(&mut st, &t.rows);
    (t, st)
}

/// The stat a master enhance material raises. Sent as a byte.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MasterEnhanceType {
    #[default]
    Str = 0,
    Dex = 1,
    Int = 2,
    Vit = 3,
    Agi = 4,
    Mag = 5,
}

impl MasterEnhanceType {
    fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::Str,
            1 => Self::Dex,
            2 => Self::Int,
            3 => Self::Vit,
            4 => Self::Agi,
            5 => Self::Mag,
            _ => return None,
        })
    }
}

/// One master enhance material item and the stat range it grants.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MasterEnhanceMaterial {
    pub item_id: u32,
    pub ability: MasterEnhanceType,
    /// The packet writes `min as u8`: -1 is 0xFF.
    pub min: i16,
    pub max: i16,
    // The name column is not kept: no game code reads it.
}

/// All master enhance materials by item id. File order is client-visible (the select packet list).
#[derive(Debug, Default, Clone)]
pub struct MasterEnhanceMaterials {
    pub items: Table<u32, MasterEnhanceMaterial>,
}

impl MasterEnhanceMaterials {
    pub fn get(&self, item_id: u32) -> Option<&MasterEnhanceMaterial> {
        self.items.get(&item_id)
    }
}

/// Line CSV, first wins. An unknown ability is rejected.
pub fn parse_master_enhance(text: &str) -> (MasterEnhanceMaterials, LoadStat) {
    let mut st = stat(MASTER_FILE);
    let mut t = MasterEnhanceMaterials::default();
    for (n, line) in s_lines(text, false) {
        st.rows += 1;
        let f: Vec<&str> = line.split(',').collect();
        let row = (|| {
            let ab: i32 = col(&f, 2)?;
            Ok::<_, String>(MasterEnhanceMaterial {
                item_id: col(&f, 0)?,
                ability: MasterEnhanceType::from_i32(ab).ok_or(format!("unknown ability {ab}"))?,
                min: col(&f, 3)?,
                max: col(&f, 4)?,
            })
        })();
        put(&mut st, &mut t.items, n, row.map(|r| (r.item_id, r)), Dup::FirstWins);
    }
    keys(&mut st, &t.items);
    (t, st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enhance_rules() {
        let (t, st) = parse_enhance_table("#h\n1,2,3,4,5,6,7,8,9,10,11,12\n1,0,0,0,0,0,0,0,0,0,0,0\n2,1\n");
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (3, 1, 1, 1));
        assert_eq!(t.get(1).map(|r| r.recycle), Some(12));
        let (m, st) = parse_master_enhance("5,a,3,-1,1\n6,b,9,0,0\n");
        assert_eq!((st.keys, st.errors), (1, 1));
        assert_eq!(m.get(5).map(|r| (r.ability, r.min)), Some((MasterEnhanceType::Vit, -1)));
    }
}
