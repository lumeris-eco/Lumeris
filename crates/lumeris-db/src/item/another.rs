//! Another-page (paper) table `DB/another_page.csv`, keyed by (paper id, level).

use super::{field, num, s_rows};
use crate::data::{LoadStat, Table};

/// One paper level. The `*_ranged_add` fields come from the ranged hit and avoid columns (header: 遠命中/遠回避).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Another {
    pub id: u32,
    /// The `type` column.
    pub kind: u8,
    pub lv: u8,
    pub paper_items1: [u32; 8],
    /// Alternative pages for the same 8 slots, checked before `paper_items1`; all 0 when the paper has none.
    pub paper_items2: [u32; 8],
    pub request_item1: u32,
    pub request_item2: u32,
    pub str: u16,
    pub mag: u16,
    pub vit: u16,
    pub dex: u16,
    pub agi: u16,
    pub ing: u16,
    pub hp_add: i16,
    pub mp_add: i16,
    pub sp_add: i16,
    pub min_atk_add: u16,
    pub max_atk_add: u16,
    pub min_matk_add: u16,
    pub max_matk_add: u16,
    pub def_add: u16,
    pub mdef_add: u16,
    pub hit_melee_add: u16,
    pub hit_ranged_add: u16,
    pub avoid_melee_add: u16,
    pub avoid_ranged_add: u16,
    /// The awake skill (id, max level at this paper level).
    pub awake_skill: (u32, u8),
    /// The skills usable while awake, (id, max level); unused slots are (0, 0).
    pub skills: [(u32, u8); 5],
    // the name column is still validated but unused
}

impl Another {
    /// Slot (0..8) that `item_id` fills on this paper: the second list first, then the first.
    pub fn page_slot(&self, item_id: u32) -> Option<usize> {
        if item_id == 0 {
            return None;
        }
        let find = |l: &[u32; 8]| l.iter().position(|&x| x == item_id);
        find(&self.paper_items2).or_else(|| find(&self.paper_items1))
    }
}

/// Paper id -> its levels in file order.
#[derive(Debug, Default, Clone)]
pub struct AnotherDb(Table<u32, Vec<Another>>);

/// One row, after every empty or `"null"` (any case) field became `"0"`.
fn parse_row(f: &[&str]) -> Result<Another, String> {
    let mut a = Another {
        id: num(f, 0)?,
        ..Another::default()
    };
    field(f, 1)?;
    a.kind = num(f, 2)?;
    a.lv = num(f, 3)?;
    for (k, v) in a.paper_items1.iter_mut().enumerate() {
        *v = num(f, 5 + k)?;
    }
    for (k, v) in a.paper_items2.iter_mut().enumerate() {
        *v = num(f, 13 + k)?;
    }
    a.request_item1 = num(f, 21)?;
    a.request_item2 = num(f, 22)?;
    a.awake_skill = (num(f, 23)?, num(f, 24)?);
    for (k, v) in a.skills.iter_mut().enumerate() {
        *v = (num(f, 25 + 2 * k)?, num(f, 26 + 2 * k)?);
    }
    [a.str, a.mag, a.vit, a.dex, a.agi, a.ing] = [
        num(f, 35)?,
        num(f, 36)?,
        num(f, 37)?,
        num(f, 38)?,
        num(f, 39)?,
        num(f, 40)?,
    ];
    [a.hp_add, a.mp_add, a.sp_add] = [num(f, 41)?, num(f, 42)?, num(f, 43)?];
    [
        a.min_atk_add,
        a.max_atk_add,
        a.min_matk_add,
        a.max_matk_add,
        a.def_add,
        a.mdef_add,
        a.hit_melee_add,
        a.hit_ranged_add,
        a.avoid_melee_add,
        a.avoid_ranged_add,
    ] = [
        num(f, 44)?,
        num(f, 45)?,
        num(f, 46)?,
        num(f, 47)?,
        num(f, 48)?,
        num(f, 49)?,
        num(f, 50)?,
        num(f, 51)?,
        num(f, 52)?,
        num(f, 53)?,
    ];
    Ok(a)
}

impl AnotherDb {
    /// Plain lines; a duplicate (id, lv) drops the row (first wins).
    pub fn parse(&mut self, file: &str, text: &str) -> LoadStat {
        s_rows(file, text, |f| {
            let f: Vec<&str> = f
                .iter()
                .map(|s| {
                    if s.is_empty() || s.eq_ignore_ascii_case("null") {
                        "0"
                    } else {
                        s
                    }
                })
                .collect();
            let a = parse_row(&f)?;
            let levels = self.0.entry_or_default(a.id);
            if levels.iter().any(|x| x.lv == a.lv) {
                return Err(format!("duplicate paper {} lv {}", a.id, a.lv));
            }
            levels.push(a);
            Ok(true)
        })
    }

    /// The entry for paper `id` at level `lv`.
    pub fn get(&self, id: u32, lv: u8) -> Option<&Another> {
        self.0.get(&id)?.iter().find(|a| a.lv == lv)
    }

    /// Number of paper ids.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Every (id, lv) entry.
    pub fn entries(&self) -> usize {
        self.0.iter().map(Vec::len).sum()
    }
}

/// Paper level of `value`: one level per filled byte.
pub fn paper_lv(value: u64) -> u8 {
    [0xFF, 0xFFFF, 0xFF_FFFF, 0xFFFF_FFFF, 0xFF_FFFF_FFFF]
        .iter()
        .filter(|&&t| value >= t)
        .count() as u8
}
