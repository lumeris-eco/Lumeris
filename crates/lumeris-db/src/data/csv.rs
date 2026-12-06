//! Line readers for the two CSV styles of the data files: record CSV ([`factory_rows`]: quoted records, trimmed
//! fields) and line CSV ([`s_lines`]: plain lines that callers split on `,` themselves).

use super::text::read_lines;

/// Per-file record ceiling. No shipped file comes close (largest: `item7.csv`, 10 952 rows).
pub const MAX_LINES: usize = 1_000_000;

/// One record-CSV record that passed the skip rules. Fields are trimmed; `get` and `fields` read `""` as `"0"`.
#[derive(Debug, Clone)]
pub struct FRow {
    /// 1-based line of the record start, for logs.
    pub line: u64,
    rec: csv::StringRecord,
}

impl FRow {
    pub fn len(&self) -> usize {
        self.rec.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rec.is_empty()
    }

    /// Field `i`, `""` read as `"0"`; `None` past the end.
    pub fn get(&self, i: usize) -> Option<&str> {
        self.rec.get(i).map(|f| if f.is_empty() { "0" } else { f })
    }

    pub fn fields(&self) -> impl Iterator<Item = &str> {
        self.rec.iter().map(|f| if f.is_empty() { "0" } else { f })
    }
}

/// A malformed CSV record (for example an unterminated quote), or the [`MAX_LINES`] ceiling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FRowError {
    pub line: u64,
    pub reason: String,
}

/// Record CSV: every record except those with fewer than 2 fields, a `#` anywhere in field 0, or an empty field 0.
/// Blank and whitespace-only lines vanish silently. Malformed records come out as `Err` for the caller to count/log.
pub fn factory_rows(text: &str) -> impl Iterator<Item = Result<FRow, FRowError>> + '_ {
    let mut rdr =
        csv::ReaderBuilder::new().has_headers(false).flexible(true).trim(csv::Trim::All).from_reader(text.as_bytes());
    let mut n = 0usize;
    let mut done = false;
    std::iter::from_fn(move || {
        while !done {
            let mut rec = csv::StringRecord::new();
            let line = rdr.position().line();
            match rdr.read_record(&mut rec) {
                Ok(false) => done = true,
                Err(e) => {
                    n += 1;
                    return Some(Err(FRowError { line, reason: e.to_string() }));
                }
                Ok(true) => {
                    n += 1;
                    if n > MAX_LINES {
                        done = true;
                        return Some(Err(FRowError { line, reason: format!("more than {MAX_LINES} records") }));
                    }
                    let line = rec.position().map_or(line, |p| p.line());
                    let f0 = rec.get(0).unwrap_or("");
                    if rec.len() < 2 || f0.is_empty() || f0.contains('#') {
                        continue;
                    }
                    return Some(Ok(FRow { line, rec }));
                }
            }
        }
        None
    })
}

/// Line CSV: lines that survive `line == ""` and `'#'` in column 0, with 1-based line numbers. No trimming and no
/// quote handling: callers `split(',')`. `skip_ws_only` also drops whitespace-only lines (`skill_timing.csv`).
/// Stops after [`MAX_LINES`] lines with a warning.
pub fn s_lines(text: &str, skip_ws_only: bool) -> impl Iterator<Item = (u32, &str)> {
    read_lines(text)
        .zip(1u32..)
        .take_while(|&(_, n)| {
            let ok = n as usize <= MAX_LINES;
            if !ok {
                tracing::warn!("more than {MAX_LINES} lines: rest of file ignored");
            }
            ok
        })
        .filter(move |(l, _)| !(l.is_empty() || l.starts_with('#') || skip_ws_only && l.trim().is_empty()))
        .map(|(l, n)| (n, l))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str) -> Vec<Vec<String>> {
        factory_rows(text).map(|r| r.unwrap().fields().map(str::to_owned).collect()).collect()
    }

    #[test]
    fn skip_rules() {
        assert!(rows(" ,5\n").is_empty());
        assert!(rows("1#2,5\n").is_empty());
        assert!(rows("7\n").is_empty());
        assert!(rows("   \n").is_empty());
        assert_eq!(rows("7,\n"), [["7", "0"]]);
        assert_eq!(rows("\u{3000}1 , \u{3000} ,\"a,\"\"b\"\"\"\n"), [["1", "0", "a,\"b\""]]);
    }

    #[test]
    fn s_rules() {
        let t = "#c\n\n1,2\n  \n\"x,y\n";
        let v: Vec<_> = s_lines(t, false).collect();
        assert_eq!(v, [(3, "1,2"), (4, "  "), (5, "\"x,y")]);
        let v: Vec<_> = s_lines(t, true).collect();
        assert_eq!(v, [(3, "1,2"), (5, "\"x,y")]);
    }
}
