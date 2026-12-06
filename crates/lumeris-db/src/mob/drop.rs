//! Drop slots of a mob row and the drop groups of `monsterdrop.csv`.

use crate::data::num::parse_int;
use crate::data::{Dup, LoadStat, Table};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DropData {
    /// 10000000 is the "no drop" placeholder of an empty slot.
    pub item_id: u32,
    /// `None` for a plain item; a treasure-group drop has `item_id` 0.
    pub treasure_group: Option<String>,
    /// Per 10000.
    pub rate: i32,
    pub party: bool,
    pub public: bool,
    // not kept (nothing reads them): public20 (never set, always false), roll, count, min/max count, time windows
}

/// Drop groups by id: the raw fields after the key, parsed lazily per mob
/// (a bad rate breaks one mob's slot, not the group).
pub type DropGroups = Table<u16, Vec<String>>;

/// What [`drop_rate`] returns for an unknown group.
pub const DEFAULT_DROP_RATE: [&str; 10] = ["0", "0", "0", "0", "0", "0", "0", "0", "0", "什么也不掉"];

/// The raw fields of group `id`, or [`DEFAULT_DROP_RATE`].
pub fn drop_rate(groups: &DropGroups, id: u16) -> Vec<&str> {
    match groups.get(&id) {
        Some(v) => v.iter().map(String::as_str).collect(),
        None => DEFAULT_DROP_RATE.to_vec(),
    }
}

/// Lines as in `s_lines`, `"" / "null" -> "0"`, key u16, first wins.
pub fn parse_drop_groups(text: &str, file: &str) -> (DropGroups, LoadStat) {
    let mut t = DropGroups::default();
    let mut st = LoadStat { file: file.to_owned(), ..LoadStat::default() };
    for (n, line) in crate::data::csv::s_lines(text, false) {
        st.rows += 1;
        let p = super::fields(line);
        let Some(key) = parse_int::<u16>(p[0]) else {
            tracing::error!("{file}:{n}: bad group id {:?}", p[0]);
            st.errors += 1;
            continue;
        };
        if t.insert(key, p[1..].iter().map(|s| (*s).to_owned()).collect(), Dup::FirstWins) {
            st.keys += 1;
        } else {
            tracing::error!("{file}:{n}: the group id:{key} is exist, skip it");
            st.dups += 1;
        }
    }
    (t, st)
}
