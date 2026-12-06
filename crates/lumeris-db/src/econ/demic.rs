//! DEMIC chip shapes and chips. The chip panels themselves live in the inventory blob (see the item module).

use std::collections::HashMap;

use super::{col, keys, num, row_err, stat};
use crate::data::csv::{factory_rows, s_lines};
use crate::data::{Dup, LoadStat, Table};

pub const MODEL_FILE: &str = "DB/demic_chip_model.csv";
pub const CHIP_FILE: &str = "DB/demic_chip.csv";

/// A chip shape. Cell coordinates are bytes, so a block has at most 256 rows/columns.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ChipModel {
    pub id: u32,
    /// `(x, y)` of the centre cell; (0, 0) when the shape marks no centre.
    pub center: (u8, u8),
    /// `(x, y)` of every non-empty cell, row-major.
    pub cells: Vec<(u8, u8)>,
}

impl ChipModel {
    /// For a chip of this shape placed at `(chip_x, chip_y)`: true when one of its cells is 4-adjacent to `(x, y)`.
    pub fn is_near(&self, chip_x: u8, chip_y: u8, x: u8, y: u8) -> bool {
        let (x, y) = (i32::from(x), i32::from(y));
        self.cells.iter().any(|&(cx, cy)| {
            let cx = i32::from(chip_x) + i32::from(cx) - i32::from(self.center.0);
            let cy = i32::from(chip_y) + i32::from(cy) - i32::from(self.center.1);
            (cy == y && (cx - x).abs() == 1) || (cx == x && (cy - y).abs() == 1)
        })
    }
}

/// All chip shapes by model id.
#[derive(Debug, Default, Clone)]
pub struct ChipModelDb {
    pub models: Table<u32, ChipModel>,
}

impl ChipModelDb {
    pub fn get(&self, id: u32) -> Option<&ChipModel> {
        self.models.get(&id)
    }
}

/// Line-CSV block file: `model,<id>` starts a block, each following line is one row of cells (0 = empty,
/// > 100 = centre).
pub fn parse_models(text: &str) -> (ChipModelDb, LoadStat) {
    let mut st = stat(MODEL_FILE);
    let mut db = ChipModelDb::default();
    // The block being filled and its next row index; `None` before the first header or inside a rejected block.
    let mut cur: Option<(u32, usize)> = None;
    for (n, line) in s_lines(text, false) {
        st.rows += 1;
        let f: Vec<&str> =
            line.split(',').map(|s| if s.is_empty() || s.eq_ignore_ascii_case("null") { "0" } else { s }).collect();
        if f[0] == "model" {
            cur = None;
            let id = match col::<u32>(&f, 1) {
                Ok(id) => id,
                Err(e) => {
                    // A bad header closes the previous block too; the rows that follow are dropped.
                    row_err(&mut st, n, e);
                    continue;
                }
            };
            // A duplicate id skips the whole duplicate block; the first model keeps only its own rows.
            if db.models.insert(id, ChipModel { id, ..ChipModel::default() }, Dup::FirstWins) {
                cur = Some((id, 0));
            } else {
                st.dups += 1;
            }
            continue;
        }
        let Some((id, y)) = cur.as_mut() else { continue };
        let row_y = *y;
        *y += 1;
        // The whole row is validated before any cell is stored; a bad row is dropped but still advances y.
        let parsed = u8::try_from(row_y).map_err(|_| "more than 256 rows".to_owned()).and_then(|ry| {
            if f.len() > 256 {
                return Err("more than 256 cells".to_owned());
            }
            let v = (0..f.len()).map(|i| col::<u8>(&f, i)).collect::<Result<Vec<_>, _>>()?;
            Ok((ry, v))
        });
        let (ry, vals) = match parsed {
            Ok(p) => p,
            Err(e) => {
                row_err(&mut st, n, e);
                continue;
            }
        };
        let Some(m) = db.models.get_mut(id) else { continue };
        for (i, (s, v)) in f.iter().zip(vals).enumerate() {
            let x = i as u8; // < 256, checked above
            // Compared as a string with "0", so " 0" is a cell.
            if *s != "0" {
                m.cells.push((x, ry));
            }
            if v > 100 {
                m.center = (x, ry);
            }
        }
    }
    keys(&mut st, &db.models);
    (db, st)
}

/// One DEMIC chip. Columns per the `demic_chip.csv` header.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ChipData {
    pub chip_id: i16,
    pub item_id: u32,
    /// The `type` column: `< 20` stat chip, `< 30` skill chip, else limit chip.
    pub kind: u8,
    /// Resolve through [`ChipModelDb`]; always present there (checked at load).
    pub model_id: u32,
    pub engage_task_chip: i16,
    pub hp_pct: i16,
    pub mp_pct: i16,
    pub sp_pct: i16,
    pub str: i16,
    pub mag: i16,
    pub vit: i16,
    pub dex: i16,
    pub agi: i16,
    pub int: i16,
    pub skills: [u32; 3],
    // The name and possible-level columns are not kept: no game code reads them.
}

/// All chips, by item id and by chip id.
#[derive(Debug, Default, Clone)]
pub struct ChipDb {
    pub items: Table<u32, ChipData>,
    by_chip: HashMap<i16, u32>,
}

impl ChipDb {
    /// The chip whose item id is `item_id`.
    pub fn get(&self, item_id: u32) -> Option<&ChipData> {
        self.items.get(&item_id)
    }

    /// The chip whose chip id is `chip_id`.
    pub fn by_chip_id(&self, chip_id: i16) -> Option<&ChipData> {
        self.by_chip.get(&chip_id).and_then(|i| self.items.get(i))
    }
}

/// Record CSV, first wins. `models` must already be loaded: every chip's model id is checked against it.
pub fn parse_chips(text: &str, models: &ChipModelDb) -> (ChipDb, LoadStat) {
    let mut st = stat(CHIP_FILE);
    let mut db = ChipDb::default();
    for r in factory_rows(text) {
        let row = match r {
            Ok(row) => row,
            Err(e) => {
                row_err(&mut st, e.line, e.reason);
                continue;
            }
        };
        st.rows += 1;
        let c = |i| row.get(i);
        let parsed = (|| {
            let model_id: u32 = num(c(7), 7)?;
            if models.get(model_id).is_none() {
                return Err(format!("unknown chip model {model_id}"));
            }
            num::<u8>(c(8), 8)?; // possible level: unused, but the row is dropped when it is not a byte
            num::<i16>(c(10), 10)?; // stack id: unused, but the row is dropped when it is not an i16
            let s = |i| num::<i16>(c(i), i);
            // hp..skill3 are read from columns 11..22 as the header names them; column 10 is the stack id.
            Ok::<_, String>(ChipData {
                chip_id: s(0)?,
                item_id: num(c(1), 1)?,
                kind: num(c(3), 3)?,
                model_id,
                engage_task_chip: s(9)?,
                hp_pct: s(11)?,
                mp_pct: s(12)?,
                sp_pct: s(13)?,
                str: s(14)?,
                mag: s(15)?,
                vit: s(16)?,
                dex: s(17)?,
                agi: s(18)?,
                int: s(19)?,
                skills: [num(c(20), 20)?, num(c(21), 21)?, num(c(22), 22)?],
            })
        })();
        // Both indexes are written only for a fully valid row, so a bad row never claims its chip id.
        match parsed {
            Ok(chip) if db.by_chip.contains_key(&chip.chip_id) => {
                row_err(&mut st, row.line, format!("duplicate chip id {}", chip.chip_id));
            }
            Ok(chip) => {
                let (cid, iid) = (chip.chip_id, chip.item_id);
                if db.items.insert(iid, chip, Dup::FirstWins) {
                    db.by_chip.insert(cid, iid);
                } else {
                    st.dups += 1;
                }
            }
            Err(e) => row_err(&mut st, row.line, e),
        }
    }
    keys(&mut st, &db.items);
    (db, st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_rules() {
        let text = "#c\nmodel,1,\n0,101,\n1,1,\nmodel,1,\n1,1,\nmodel,x\n1\nmodel,2\n1,300,1\n0,1\n";
        let (db, st) = parse_models(text);
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (10, 2, 1, 2));
        assert_eq!(db.get(1), Some(&ChipModel { id: 1, center: (1, 0), cells: vec![(1, 0), (0, 1), (1, 1)] }));
        // the bad row is dropped but still takes its y
        assert_eq!(db.get(2).map(|m| m.cells.clone()), Some(vec![(1, 1)]));
    }

    #[test]
    fn chip_dup_chip_id_skips_row() {
        let (models, _) = parse_models("model,7\n101\n");
        let row = |chip: &str, item: &str| format!("{chip},{item},n,10,0,0,0,7,1,0,-1,0,0,0,1,0,0,0,0,0,0,0,0,x,\n");
        let text = format!("{}{}{}", row("1", "100"), row("1", "200"), row("2", "300"));
        let (db, st) = parse_chips(&text, &models);
        assert_eq!((st.keys, st.errors), (2, 1));
        assert_eq!(db.by_chip_id(1).map(|c| (c.item_id, c.str)), Some((100, 1)));
        assert_eq!(db.by_chip_id(2).map(|c| c.item_id), Some(300));
        assert!(db.get(200).is_none());
        let bad_stack = row("3", "400").replacen(",-1,", ",x,", 1);
        assert_eq!(parse_chips(&bad_stack, &models).1.errors, 1);
    }
}
