//! Event data: city-defence-war (ODWar) and Knight Drill (Enshu) layouts, the DefWar record. Runtime state lives in
//! the map server.

use std::hash::Hash;

use crate::data::xml::{XmlRecord, parse_document, parse_xml_bytes, walk_factory};
use crate::data::{Dup, LoadCx, LoadStat, Table};

pub mod defwar;
pub mod enshu;
pub mod odwar;

pub use defwar::DefWar;
pub use enshu::{EnshuDb, EnshuEndCondition, EnshuMap, EnshuObject, load_enshu, parse_enshu};
pub use odwar::{OdWar, OdWarDb, Symbol, Wave, load_odwar, parse_odwar};

/// Parses an integer for the XML tables of this module; the error names what failed.
pub(crate) fn num<T: TryFrom<i128>>(s: &str, what: &str) -> Result<T, String> {
    crate::data::num::parse_int(s).ok_or_else(|| format!("{what}: bad number {s:?}"))
}

/// XML table walk over decoded text: one record per root child, last wins, per-node errors logged.
/// A malformed document leaves the table empty.
pub(crate) fn fx_table<R: XmlRecord, K: Hash + Eq>(
    file: &str,
    text: &str,
    key: impl Fn(&R) -> K,
) -> (Table<K, R>, LoadStat) {
    let mut stat = LoadStat { file: file.to_owned(), ..LoadStat::default() };
    let mut t = Table::default();
    match parse_document(text) {
        Err(e) => {
            tracing::warn!("{file}: {e}; table left empty");
            stat.errors = 1;
        }
        Ok(doc) => {
            for (r, errs) in walk_factory::<R>(doc.root_element()) {
                stat.rows += 1;
                for e in &errs {
                    tracing::warn!("{file}: {e}");
                }
                stat.errors += errs.len() as u32;
                if !t.insert(key(&r), r, Dup::LastWins) {
                    stat.dups += 1;
                }
            }
        }
    }
    stat.keys = t.len() as u32;
    (t, stat)
}

/// [`fx_table`] over an optional file: missing or undecodable is `warn!` and an empty table.
pub(crate) fn load_fx<R: XmlRecord, K: Hash + Eq>(cx: &mut LoadCx, file: &str, key: impl Fn(&R) -> K) -> Table<K, R> {
    let text =
        cx.read_bytes_opt(file).and_then(|b| parse_xml_bytes(&b).map_err(|e| tracing::warn!("{file}: {e}")).ok());
    let (t, stat) = match text {
        Some(text) => fx_table(file, &text, key),
        None => (Table::default(), LoadStat { file: file.to_owned(), errors: 1, ..LoadStat::default() }),
    };
    cx.report.push(stat);
    t
}
