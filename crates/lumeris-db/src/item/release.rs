//! Equipment release ranges from `DB/equipment_release.csv`. The random roll itself lives in the game logic.

use super::{f_rows, field, num};
use crate::data::{Dup, LoadStat, Table};
use crate::global::{Element, ElementArray};

/// One release row: (min, max) per ability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRelease {
    pub id: u32,
    /// HP, MP, SP, Weight, Volume, STR, DEX, INT, VIT, AGI, MAG, ATK1, ATK2, ATK3, MATK, DEF_ADD, MDEF_ADD, SHIT,
    /// LHIT, MHIT, SAVOID, LAVOID, MAVOID, CRIT, CAVOID. Some rows have min > max; the roll decides how to read them.
    pub ranges: [(i16, i16); 25],
    /// loaded but never applied by the release roll
    pub elements: ElementArray<(i16, i16)>,
    // the name column is read past and not kept
}

#[derive(Debug, Default, Clone)]
pub struct ItemReleaseDb(Table<u32, ItemRelease>);

/// Element columns 52..65 are in file order, not enum order.
const ELEMENT_COLS: [Element; 7] = [
    Element::Neutral,
    Element::Holy,
    Element::Dark,
    Element::Earth,
    Element::Water,
    Element::Fire,
    Element::Wind,
];

fn parse_row(f: &[&str]) -> Result<ItemRelease, String> {
    let id = num(f, 0)?;
    field(f, 1)?;
    let pair = |c: usize| -> Result<(i16, i16), String> { Ok((num(f, c)?, num(f, c + 1)?)) };
    let mut ranges = [(0, 0); 25];
    for (k, r) in ranges.iter_mut().enumerate() {
        *r = pair(2 + 2 * k)?;
    }
    let mut elements = ElementArray::default();
    for (k, e) in ELEMENT_COLS.iter().enumerate() {
        elements[*e] = pair(52 + 2 * k)?;
    }
    Ok(ItemRelease {
        id,
        ranges,
        elements,
    })
}

impl ItemReleaseDb {
    /// Rows as in `f_rows`, first id wins.
    pub fn parse(&mut self, file: &str, text: &str) -> LoadStat {
        f_rows(file, text, |f| {
            let r = parse_row(f)?;
            Ok(self.0.insert(r.id, r, Dup::FirstWins))
        })
    }

    /// Rows in file order.
    pub fn iter(&self) -> impl Iterator<Item = &ItemRelease> {
        self.0.iter()
    }

    pub fn get(&self, id: u32) -> Option<&ItemRelease> {
        self.0.get(&id)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
