//! Titles: `title_info.csv`.
use crate::data::csv::factory_rows;
use crate::data::num::parse_int;
use crate::data::{Dup, LoadCx, LoadError, LoadStat, Table};

/// One player title and its stat bonuses. The category, difficulty, hit_magic and avoid_magic columns are
/// validated on load but not kept.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Title {
    pub id: u32,
    pub name: String,
    pub hp: i32,
    pub mp: i32,
    pub sp: i32,
    pub atk_min: i32,
    pub atk_max: i32,
    pub matk_min: i32,
    pub matk_max: i32,
    pub def: i32,
    pub mdef: i32,
    pub hit_melee: i32,
    pub hit_range: i32,
    pub avoid_melee: i32,
    pub avoid_range: i32,
    pub cri: i32,
    pub cri_avoid: i32,
    pub aspd: i32,
    pub cspd: i32,
    pub prerequisite_count: u32,
    /// File order; the client sees this order in the player title packet.
    pub prerequisites: Vec<(u32, u64)>,
}

/// Titles by id; on a duplicate id the first row wins.
#[derive(Debug, Default, Clone)]
pub struct TitleDb(pub Table<u32, Title>);

impl TitleDb {
    pub fn get(&self, id: u32) -> Option<&Title> {
        self.0.get(&id)
    }
}

/// Parses one row. Columns 2, 3, 78 and 81 are validated but not kept, so a bad value there still rejects the row.
fn parse_row(f: &[&str]) -> Result<Title, String> {
    let col = |i: usize| f.get(i).copied().ok_or_else(|| format!("missing column {i}"));
    let int = |i: usize| col(i).and_then(|s| parse_int::<i32>(s).ok_or_else(|| format!("column {i}: bad number")));
    col(2)?;
    int(78)?; // hit_magic
    int(81)?; // avoid_magic
    parse_int::<u8>(col(3)?).ok_or("column 3: bad difficulty")?;
    let n = parse_int::<u32>(col(86)?).ok_or("column 86: bad count")?;
    if 87 + 2 * u64::from(n) > f.len() as u64 {
        return Err(format!("{n} prerequisites but {} columns", f.len()));
    }
    let mut prerequisites: Vec<(u32, u64)> = Vec::with_capacity(n as usize);
    let mut seen = std::collections::HashSet::new();
    for k in 0..n as usize {
        let key = parse_int::<u32>(f[87 + 2 * k]).ok_or("bad prerequisite id")?;
        let val = parse_int::<u64>(f[88 + 2 * k]).ok_or("bad prerequisite value")?;
        if !seen.insert(key) {
            return Err(format!("duplicate prerequisite {key}"));
        }
        prerequisites.push((key, val));
    }
    Ok(Title {
        id: parse_int(col(0)?).ok_or("bad id")?,
        name: col(4)?.to_owned(),
        hp: int(63)?,
        mp: int(64)?,
        sp: int(65)?,
        atk_min: int(66)?,
        atk_max: int(67)?,
        matk_min: int(72)?,
        matk_max: int(73)?,
        def: int(74)?,
        mdef: int(75)?,
        hit_melee: int(76)?,
        hit_range: int(77)?,
        avoid_melee: int(79)?,
        avoid_range: int(80)?,
        cri: int(82)?,
        cri_avoid: int(83)?,
        aspd: int(84)?,
        cspd: int(85)?,
        prerequisite_count: n,
        prerequisites,
    })
}

pub fn parse_titles(text: &str) -> (TitleDb, LoadStat) {
    let mut st = LoadStat::default();
    let mut t = Table::default();
    for r in factory_rows(text) {
        st.rows += 1;
        let row = r.map_err(|e| e.reason).and_then(|r| {
            let f: Vec<&str> = r.fields().collect();
            parse_row(&f).map_err(|e| format!("line {}: {e}", r.line))
        });
        match row {
            Ok(x) => {
                if !t.insert(x.id, x, Dup::FirstWins) {
                    st.dups += 1;
                }
            }
            Err(e) => {
                tracing::warn!("title_info.csv: {e}");
                st.errors += 1;
            }
        }
    }
    st.keys = t.len() as u32;
    (TitleDb(t), st)
}

/// Loads `title_info.csv`.
pub fn load(cx: &mut LoadCx) -> Result<TitleDb, LoadError> {
    const FILE: &str = "DB/title_info.csv";
    let (db, st) = parse_titles(&cx.read_text(FILE)?);
    cx.report.push(LoadStat { file: FILE.into(), ..st });
    Ok(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, prereq: &[&str]) -> String {
        let mut f: Vec<String> = (0..87).map(|i| i.to_string()).collect();
        f[0] = id.into();
        f[3] = "1".into();
        f[4] = "Name".into();
        f[86] = (prereq.len() / 2).to_string();
        f.extend(prereq.iter().map(|s| s.to_string()));
        f.join(",")
    }

    #[test]
    fn rows() {
        let text = [
            row("1", &["300000000", "1", "5", "18446744073709551615"]),
            row("2", &["7", "1", "7", "2"]),
            row("3", &["7"]),
            row("1", &[]),
        ]
        .join("\n");
        let (db, st) = parse_titles(&format!("{text}\n{}\n", row("4", &[]).replace(",1,Name,", ",x,Name,")));
        let t = db.get(1).unwrap();
        assert_eq!((t.name.as_str(), t.hp, t.matk_min, t.avoid_melee, t.cri, t.cspd), ("Name", 63, 72, 79, 82, 85));
        assert_eq!(t.prerequisites, [(300000000, 1), (5, u64::MAX)]);
        assert!(db.get(2).is_none() && db.get(4).is_none());
        // row 3 declares 0 prerequisites (count "1/2" = 0) and has a spare column: loaded
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (5, 2, 1, 2));
    }
}
