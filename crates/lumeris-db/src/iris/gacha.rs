//! `iris_gacha_blank.csv` and `iris_gacha_window.csv`.

use crate::data::{Dup, LoadStat, Table};
use crate::partner::{col, num, s_rows};

/// A blank card and its count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrisExchangeInfo {
    pub item_id: u32,
    pub count: u32,
}

/// One iris gacha entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrisGacha {
    pub item_id: u32,
    pub pay_flag: u32,
    pub session_id: u32,
    pub session_name: String,
    pub page_id: u32,
    /// From the blank table.
    pub count: u32,
}

/// `(pay_flag, session_id, item_id)`.
pub type GachaKey = (u32, u32, u32);

/// `iris_gacha_blank.csv`: [`s_rows`] lines without the empty-or-`"null"` -> `"0"` pass, first id kept.
pub fn parse_blank(file: &str, text: &str) -> (Table<u32, IrisExchangeInfo>, LoadStat) {
    let mut t = Table::default();
    let mut st = s_rows(file, text, false, |p| {
        let e = IrisExchangeInfo { item_id: num(p, 0)?, count: num(p, 1)? };
        Ok(t.insert(e.item_id, e, Dup::FirstWins))
    });
    st.keys = t.len() as u32;
    (t, st)
}

/// `iris_gacha_window.csv`: [`s_rows`] lines without the empty-or-`"null"` -> `"0"` pass, first key kept; an item
/// missing from the blank table drops the row.
pub fn parse_window(
    file: &str,
    text: &str,
    blank: &Table<u32, IrisExchangeInfo>,
) -> (Table<GachaKey, IrisGacha>, LoadStat) {
    let mut t = Table::default();
    let mut st = s_rows(file, text, false, |p| {
        let item_id = num(p, 4)?;
        let g = IrisGacha {
            pay_flag: num(p, 0)?,
            session_id: num(p, 1)?,
            session_name: col(p, 2)?.to_owned(),
            page_id: num(p, 3)?,
            item_id,
            count: blank.get(&item_id).ok_or_else(|| format!("item {item_id} not in the blank table"))?.count,
        };
        Ok(t.insert((g.pay_flag, g.session_id, g.item_id), g, Dup::FirstWins))
    });
    st.keys = t.len() as u32;
    (t, st)
}
