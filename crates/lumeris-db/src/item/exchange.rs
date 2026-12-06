//! Item exchange tables: `DB/exchange_list.csv` and `DB/exchange.csv`.

use super::{field, num, s_rows};
use crate::data::num::parse_int;
use crate::data::{Dup, LoadStat, Table};

/// Item id -> original item id (first wins).
#[derive(Debug, Default, Clone)]
pub struct ItemExchangeListDb(Table<u32, u32>);

impl ItemExchangeListDb {
    /// Plain lines: col 0 item id, col 1 original item id.
    pub fn parse(&mut self, file: &str, text: &str) -> LoadStat {
        s_rows(file, text, |f| {
            let (item_id, ori): (u32, u32) = (num(f, 0)?, num(f, 1)?);
            Ok(self.0.insert(item_id, ori, Dup::FirstWins))
        })
    }

    /// Original item ids in file order.
    pub fn ori_item_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.0.iter().copied()
    }

    /// The original item id of `item_id`.
    pub fn ori_item_id(&self, item_id: u32) -> Option<u32> {
        self.0.get(&item_id).copied()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Exchange targets of one original item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exchange {
    pub ori_item_id: u32,
    /// The non-zero target ids only, so a client-sent target 0 never matches.
    pub targets: Vec<u32>,
}

/// Original item id -> exchange (first wins).
#[derive(Debug, Default, Clone)]
pub struct ExchangeDb(Table<u32, Exchange>);

/// Ids are cols 3..=18, each with its unused name 18 columns later. All 16 id columns are kept.
fn parse_row(f: &[&str]) -> Result<Exchange, String> {
    num::<i16>(f, 0)?;
    num::<i16>(f, 1)?;
    let ori_item_id = num(f, 2)?;
    num::<i16>(f, 19)?;
    field(f, 20)?;
    let mut targets = Vec::new();
    for c in 3..=18 {
        let s = field(f, c)?;
        let id = if s == "0" {
            0
        } else {
            parse_int::<u32>(s).unwrap_or(0)
        };
        if id != 0 {
            field(f, c + 18)?;
            targets.push(id);
        }
    }
    Ok(Exchange {
        ori_item_id,
        targets,
    })
}

impl ExchangeDb {
    /// Plain lines, first original item id wins.
    pub fn parse(&mut self, file: &str, text: &str) -> LoadStat {
        s_rows(file, text, |f| {
            let e = parse_row(f)?;
            Ok(self.0.insert(e.ori_item_id, e, Dup::FirstWins))
        })
    }

    pub fn get(&self, ori_item_id: u32) -> Option<&Exchange> {
        self.0.get(&ori_item_id)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
