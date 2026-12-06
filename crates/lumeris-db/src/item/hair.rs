//! Hair table `DB/hair_info.csv`, a list (duplicates kept, file order).

use super::{field, num, s_rows};
use crate::data::LoadStat;

/// One hair style item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hair {
    pub item_id: u32,
    pub gender: u8,
    pub hair_style: i16,
    pub hair_wig: i16,
    pub manage_group: i16,
    pub hair_name: String,
    pub wig_name: String,
    pub npc_before_say: String,
    pub npc_after_say: String,
    pub remarks: String,
}

#[derive(Debug, Default, Clone)]
pub struct HairDb(Vec<Hair>);

fn parse_row(f: &[&str]) -> Result<Hair, String> {
    let s = |i: usize| field(f, i).map(str::to_owned);
    Ok(Hair {
        item_id: num(f, 0)?,
        gender: num(f, 1)?,
        hair_style: num(f, 2)?,
        hair_wig: num(f, 3)?,
        manage_group: num(f, 4)?,
        hair_name: s(5)?,
        wig_name: s(6)?,
        npc_before_say: s(7)?,
        npc_after_say: s(8)?,
        remarks: s(9)?,
    })
}

impl HairDb {
    /// Plain lines; a bad line is dropped.
    pub fn parse(&mut self, file: &str, text: &str) -> LoadStat {
        s_rows(file, text, |f| {
            self.0.push(parse_row(f)?);
            Ok(true)
        })
    }

    /// All hair entries in file order.
    pub fn hairs(&self) -> &[Hair] {
        &self.0
    }
}
