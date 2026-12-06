//! `IrisCard` and `iris_card.csv`.

use super::AbilityVector;
use crate::data::{Dup, LoadStat, Table};
use crate::global::ElementArray;
use crate::partner::{col, f_rows, num};

/// Iris card rarity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Rarity {
    Common = 1,
    Uncommon = 2,
    Rare = 3,
    SuperRare = 4,
    Special = 5,
}

/// One iris card.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IrisCard {
    /// Equal to the card's item id.
    pub id: u32,
    pub name: String,
    pub serial: String,
    pub page: u32,
    /// Raw: any i32 from the file is kept; see [`Self::rarity`].
    pub rarity: i32,
    pub next_card: u32,
    pub rank: i32,
    pub elements: ElementArray<i32>,
    /// (ability vector id, value) in column order; only vectors that exist.
    pub abilities: Vec<(u32, i32)>,
}

impl IrisCard {
    pub fn rarity(&self) -> Option<Rarity> {
        use Rarity::*;
        [Common, Uncommon, Rare, SuperRare, Special].into_iter().find(|r| *r as i32 == self.rarity)
    }
}

/// `iris_card.csv` rows ([`f_rows`]), first id wins. An ability whose vector id is unknown (incl. 0) is ignored, and
/// its value column is not parsed; the same vector twice drops the row.
pub fn parse_cards(file: &str, text: &str, vectors: &Table<u32, AbilityVector>) -> (Table<u32, IrisCard>, LoadStat) {
    let mut t = Table::default();
    let mut st = f_rows(file, text, |p| {
        let mut c = IrisCard {
            id: num(p, 0)?,
            name: col(p, 3)?.to_owned(),
            serial: col(p, 5)?.to_owned(),
            page: num(p, 6)?,
            ..Default::default()
        };
        num::<u32>(p, 7)?;
        c.rarity = num(p, 8)?;
        num::<u32>(p, 9)?;
        c.next_card = num(p, 10)?;
        c.rank = num(p, 11)?;
        col(p, 14)?; // the three flag columns never fail to parse
        for (i, e) in c.elements.0.iter_mut().enumerate() {
            *e = num(p, 15 + i)?;
        }
        for i in 0..3 {
            let vid: u32 = num(p, 22 + 2 * i)?;
            if vectors.contains_key(&vid) {
                if c.abilities.iter().any(|&(v, _)| v == vid) {
                    return Err(format!("vector {vid} twice"));
                }
                c.abilities.push((vid, num(p, 23 + 2 * i)?));
            }
        }
        Ok(t.insert(c.id, c, Dup::FirstWins))
    });
    st.keys = t.len() as u32;
    (t, st)
}
