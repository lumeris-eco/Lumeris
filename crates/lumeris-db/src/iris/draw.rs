//! `IrisDrawRate.csv`: rarity rates per gacha.

use super::GachaKey;
use crate::data::{Dup, LoadStat, Table};
use crate::partner::{num, s_rows};

/// The rates are cumulative thresholds against a roll in 0..1000.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrisDrawRate {
    pub session_id: u32,
    pub pay_flag: u32,
    pub item_id: u32,
    pub uncommon_rate: i32,
    pub rarity_rate: i32,
    pub super_rarity_rate: i32,
    // column 3 (common rate) is parsed but not stored
}

/// [`s_rows`] lines without the empty-or-`"null"` -> `"0"` pass; keyed by `(pay_flag, session_id, item_id)` like
/// the gacha table; last row wins.
pub fn parse_draw_rates(file: &str, text: &str) -> (Table<GachaKey, IrisDrawRate>, LoadStat) {
    let mut t = Table::default();
    let mut st = s_rows(file, text, false, |p| {
        let (session_id, pay_flag, item_id) = (num(p, 0)?, num(p, 1)?, num(p, 2)?);
        num::<i32>(p, 3)?;
        let r = IrisDrawRate {
            session_id,
            pay_flag,
            item_id,
            uncommon_rate: num(p, 4)?,
            rarity_rate: num(p, 5)?,
            super_rarity_rate: num(p, 6)?,
        };
        Ok(t.insert((pay_flag, session_id, item_id), r, Dup::LastWins))
    });
    st.keys = t.len() as u32;
    (t, st)
}
