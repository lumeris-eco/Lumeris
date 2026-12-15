//! Partner action cubes from `partner_actcube.csv`.

use super::{col, num, s_rows, try_num};
use crate::data::{Dup, LoadStat, Table};

/// Kind of a partner action cube.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PartnerCubeType {
    Condition = 0,
    Action = 1,
    ActiveSkill = 2,
    PassiveSkill = 3,
}

/// One action cube row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActCube {
    pub unique_id: u16,
    pub item_id: u32,
    /// raw: any i32 is kept; see [`Self::kind`]
    pub cube_type: i32,
    pub name: String,
    pub partner_rank: u8,
    pub system_id: u8,
    pub reliability: u8,
    pub rebirth: u8,
    pub skill_id: u32,
    pub action_id: i32,
    pub parameter1: i32,
    pub parameter2: i32,
    // the third parameter column is validated but not kept
    /// 任意設定フラグ: the player sets the HP % and the target of the row instead of `parameter1` / `parameter2`.
    pub free: bool,
}

impl ActCube {
    pub fn kind(&self) -> Option<PartnerCubeType> {
        use PartnerCubeType::*;
        [Condition, Action, ActiveSkill, PassiveSkill].get(usize::try_from(self.cube_type).ok()?).copied()
    }
}

/// Two indexes (by item id, by unique id) over one row list. A duplicate key is dropped for that index only, so a
/// row can live in one index and not the other.
#[derive(Debug, Default)]
pub struct CubeDb {
    rows: Vec<ActCube>,
    by_item: Table<u32, u32>,
    by_unique: Table<u16, u32>,
}

impl CubeDb {
    /// The cube of item `item_id`.
    pub fn get_cube_item_id(&self, item_id: u32) -> Option<&ActCube> {
        self.by_item.get(&item_id).map(|&i| &self.rows[i as usize])
    }

    /// The cube with unique id `unique_id`.
    pub fn get_cube_unique_id(&self, unique_id: u16) -> Option<&ActCube> {
        self.by_unique.get(&unique_id).map(|&i| &self.rows[i as usize])
    }

    /// Cubes of the unique-id index, in insertion order.
    pub fn by_unique(&self) -> impl Iterator<Item = &ActCube> {
        self.by_unique.iter().map(|&i| &self.rows[i as usize])
    }

    pub fn len_by_item(&self) -> usize {
        self.by_item.len()
    }

    pub fn len_by_unique(&self) -> usize {
        self.by_unique.len()
    }
}

/// Index of the description field: the first field with `$R`, else the longest one over 15 UTF-16 units
/// (first wins on ties), else 18.
fn find_description_index(p: &[&str], start: usize, end: usize) -> usize {
    let mut best = None;
    let mut best_len = 15;
    for (i, f) in p.iter().enumerate().take(end).skip(start) {
        if f.contains("$R") {
            return i;
        }
        let len = f.encode_utf16().count();
        if len > best_len {
            best_len = len;
            best = Some(i);
        }
    }
    best.unwrap_or(18)
}

/// Rows as in `s_rows` with the `"" / "null" -> "0"` pass. The description is variable-width (it may hold commas),
/// so the action block is read from the row end and the skill id right after the description.
pub fn parse_actcube(file: &str, text: &str) -> (CubeDb, LoadStat) {
    let mut db = CubeDb::default();
    let mut st = s_rows(file, text, true, |p| {
        let c = cube_row(p)?;
        let i = db.rows.len() as u32;
        let by_item = db.by_item.insert(c.item_id, i, Dup::FirstWins);
        let by_unique = db.by_unique.insert(c.unique_id, i, Dup::FirstWins);
        if by_item || by_unique {
            db.rows.push(c);
        }
        Ok(by_item && by_unique)
    });
    st.keys = db.by_unique.len() as u32;
    (db, st)
}

fn cube_row(p: &[&str]) -> Result<ActCube, String> {
    let n = p.len();
    let unique_id = num(p, 0)?;
    let item_id = num(p, 1)?;
    let cube_type = num(p, 2)?;
    let name = col(p, 3)?.to_owned();
    let partner_rank = num(p, 4)?;
    let system_id = num(p, 5)?;
    let reliability = num(p, 16)?;
    let end = n.checked_sub(6).ok_or("fewer than 6 fields")?;
    let action_id = num(p, end)?;
    let parameter1 = num(p, n - 5)?;
    let parameter2 = num(p, n - 4)?;
    num::<i32>(p, n - 3)?; // third parameter: validated, not kept
    let free = try_num::<i32>(p, n - 2).is_some_and(|f| f == 1);
    let desc = find_description_index(p, 17, end);
    // column 17 is read whenever desc > 17 (also for the fallback 18), so a missing column is a row error there
    let rebirth = if desc > 17 {
        col(p, 17)?;
        try_num(p, 17).unwrap_or(0)
    } else {
        0
    };
    let skill_id = if desc + 1 < end { try_num(p, desc + 1).unwrap_or(0) } else { 0 };
    Ok(ActCube {
        unique_id,
        item_id,
        cube_type,
        name,
        partner_rank,
        system_id,
        reliability,
        rebirth,
        skill_id,
        action_id,
        parameter1,
        parameter2,
        free,
    })
}
