//! `EXP.csv`: cumulative experience per level and level kind.

use crate::data::csv::factory_rows;
use crate::data::num::parse_int;
use crate::data::{Dup, LoadCx, LoadError, LoadStat, Table};

/// Cumulative EXP needed for `level`, per level kind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PcLevel {
    pub level: u8,
    /// `CLEVEL`
    pub cexp: u64,
    /// `CLEVEL2` (rebirth)
    pub cexp2: u64,
    /// `JLEVEL`
    pub jexp: u64,
    /// `JLEVEL2` and `JLEVEL2T`
    pub jexp2: u64,
    /// `JLEVEL3`
    pub jexp3: u64,
    /// `DUALJ`
    pub dualjexp: u64,
}

/// What the level lookup returns for an unknown level or level kind (`u32::MAX`, not `u64::MAX`).
pub const EXP_UNKNOWN: u64 = u32::MAX as u64;

#[derive(Debug, Default, Clone)]
pub struct ExpTable {
    levels: Table<u32, PcLevel>,
}

impl ExpTable {
    pub fn get(&self, level: u32) -> Option<&PcLevel> {
        self.levels.get(&level)
    }

    pub fn len(&self) -> usize {
        self.levels.len()
    }

    pub fn is_empty(&self) -> bool {
        self.levels.is_empty()
    }

    /// [`factory_rows`] records, columns `level, cexp, cexp2, jexp, jexp2, jexp3, dualjexp`; first level wins.
    pub fn parse(text: &str, file: &str) -> (Self, LoadStat) {
        let mut t = Self::default();
        let mut st = LoadStat { file: file.to_owned(), ..LoadStat::default() };
        for r in factory_rows(text) {
            st.rows += 1;
            let row = r.map_err(|e| format!("line {}: {}", e.line, e.reason)).and_then(|r| {
                let f = |i: usize| {
                    r.get(i).and_then(parse_int::<u64>).ok_or_else(|| format!("line {}: column {i}", r.line))
                };
                let level = r.get(0).and_then(parse_int::<u8>).ok_or_else(|| format!("line {}: bad level", r.line))?;
                Ok(PcLevel {
                    level,
                    cexp: f(1)?,
                    cexp2: f(2)?,
                    jexp: f(3)?,
                    jexp2: f(4)?,
                    jexp3: f(5)?,
                    dualjexp: f(6)?,
                })
            });
            match row {
                Ok(l) => {
                    if t.levels.insert(u32::from(l.level), l, Dup::FirstWins) {
                        st.keys += 1;
                    } else {
                        st.dups += 1;
                    }
                }
                Err(e) => {
                    tracing::error!("{file}: {e}");
                    st.errors += 1;
                }
            }
        }
        (t, st)
    }
}

/// Loads `EXP.csv` (before the server starts listening).
pub fn load(cx: &mut LoadCx) -> Result<ExpTable, LoadError> {
    let (t, st) = ExpTable::parse(&cx.read_text("DB/EXP.csv")?, "DB/EXP.csv");
    cx.report.push(st);
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        let (t, st) =
            ExpTable::parse("\u{FEFF}#LV,a\n1,0,0,0,0,0,0\n2,55,165,55,318,951,125000000 \n2,1,1,1,1,1,1\n3,1\n", "e");
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (4, 2, 1, 1));
        assert_eq!(t.get(2).unwrap().dualjexp, 125_000_000);
        assert!(t.get(3).is_none());
    }
}
