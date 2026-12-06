//! Periodic announcements from `Announce.csv`. Scheduling belongs to the map server.

use crate::data::csv::s_lines;
use crate::data::num::parse_int;
use crate::data::{LoadCx, LoadError, LoadStat};

/// One periodic broadcast; both times in ms.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Announce {
    pub due_ms: i32,
    pub period_ms: i32,
    pub text: String,
}

/// Plain comma-split lines: columns after 2 are dropped, so the text cannot contain commas. Bad lines are
/// skipped and logged at debug level.
pub fn parse_announce(text: &str) -> Vec<Announce> {
    s_lines(text, false)
        .filter_map(|(n, line)| {
            let p: Vec<&str> = line.split(',').collect();
            let (Some(due), Some(period), Some(text)) =
                (p.first().and_then(|s| parse_int(s)), p.get(1).and_then(|s| parse_int(s)), p.get(2))
            else {
                tracing::debug!("Announce.csv:{n}: skipped");
                return None;
            };
            // a period <= 0 is rejected: it would fire on every scheduler tick
            if period <= 0 {
                tracing::warn!("Announce.csv:{n}: period {period} <= 0, skipped");
                return None;
            }
            Some(Announce { due_ms: due, period_ms: period, text: (*text).to_owned() })
        })
        .collect()
}

/// Loads `DB/Announce.csv` (required: loading fails without it), before the server starts listening.
pub fn load(cx: &mut LoadCx) -> Result<Vec<Announce>, LoadError> {
    const FILE: &str = "DB/Announce.csv";
    let text = cx.read_text(FILE)?;
    let v = parse_announce(&text);
    let rows = s_lines(&text, false).count() as u32;
    let keys = v.len() as u32;
    cx.report.push(LoadStat { file: FILE.to_owned(), rows, keys, dups: 0, errors: rows - keys });
    Ok(v)
}
