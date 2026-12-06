//! Furniture table `DB/furniture.csv`.

use super::{f_rows, num};
use crate::data::num::parse_int;
use crate::data::{Dup, LoadStat, Table};

/// One furniture item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Furniture {
    pub item_id: u32,
    pub name: String,
    pub pict_id: u32,
    /// col 6 (種類): 0, 1 or 2
    pub kind: u8,
    pub event_id: u32,
    pub default_motion: u16,
    pub motion: Vec<u16>,
    pub capacity: u16,
    /// col 9 (家マップID): 0, 75000000 or 75100000
    pub house_map_id: u32,
}

#[derive(Debug, Default, Clone)]
pub struct FurnitureDb(Table<u32, Furniture>);

/// Column layout: kind = col 6, event id = col 7, capacity = col 8 (タンス枠数), house map = col 9,
/// motion = col 16 (モーションID). The file has one motion column, so it is both `default_motion` and the only
/// `motion` entry, which is the motion the client plays.
/// Numeric columns never drop the row; a missing or bad column reads as 0.
fn parse_row(f: &[&str]) -> Furniture {
    let u = |i: usize| f.get(i).and_then(|s| parse_int::<u32>(s)).unwrap_or(0);
    let clamp = |v: u32| v.min(u32::from(u16::MAX)) as u16;
    let motion = clamp(u(16));
    Furniture {
        item_id: 0,
        name: match f.get(1) {
            None | Some(&"0") | Some(&"") => "_".to_owned(),
            Some(s) => (*s).to_owned(),
        },
        pict_id: u(2),
        kind: u(6).min(u8::MAX.into()) as u8,
        event_id: u(7),
        default_motion: motion,
        motion: if motion > 0 { vec![motion] } else { Vec::new() },
        capacity: clamp(u(8)),
        house_map_id: u(9),
    }
}

impl FurnitureDb {
    /// Trimmed rows, first item id wins.
    pub fn parse(&mut self, file: &str, text: &str) -> LoadStat {
        f_rows(file, text, |f| {
            let item_id = num(f, 0)?;
            Ok(self.0.insert(
                item_id,
                Furniture {
                    item_id,
                    ..parse_row(f)
                },
                Dup::FirstWins,
            ))
        })
    }

    /// An unknown id is `None`.
    pub fn get(&self, item_id: u32) -> Option<&Furniture> {
        self.0.get(&item_id)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
