//! Dual job tables. Per-player dual-job progress is stored with the character, not here.

use super::{col, keys, put, row_err, stat};
use crate::data::csv::s_lines;
use crate::data::{Dup, LoadStat, Table};

pub const INFO_FILE: &str = "DB/dualjob_info.csv";
pub const SKILL_FILE: &str = "DB/dualjob_skill_learn.csv";

/// One dual job and the job it belongs to at each job tier.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DualJobInfo {
    pub id: u8,
    pub base_job: u8,
    pub expert_job: u8,
    pub technical_job: u8,
    pub chronicle_job: u8,
    // The name and description columns are not kept: no game code reads them.
}

/// One skill a dual job can learn, with the dual-job level each skill level needs.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DualJobSkill {
    pub dual_job_id: u8,
    pub skill_id: u16,
    /// Skill level `n` is available from dual-job level `learn_level[n - 1]`; 0 = level `n` does not exist.
    pub learn_level: [u8; 10],
    // The skill name and skill job id columns are not kept: no game code reads them.
}

impl DualJobSkill {
    /// Skill level reached at `dual_job_level`: the entries with `0 < l <= dual_job_level`.
    // 0 entries mark levels that do not exist and are never counted.
    pub fn skill_level(&self, dual_job_level: u8) -> u8 {
        self.learn_level.iter().filter(|&&l| l > 0 && l <= dual_job_level).count() as u8
    }
}

/// Both dual job tables.
#[derive(Debug, Default, Clone)]
pub struct DualJobDb {
    pub info: Table<u8, DualJobInfo>,
    /// Per dual job id, file order.
    pub skills: Table<u8, Vec<DualJobSkill>>,
}

impl DualJobDb {
    pub fn info(&self, id: u8) -> Option<&DualJobInfo> {
        self.info.get(&id)
    }

    pub fn skills(&self, id: u8) -> &[DualJobSkill] {
        self.skills.get(&id).map_or(&[], Vec::as_slice)
    }
}

/// Line CSV without the empty -> "0" rule; a duplicate id overwrites (last wins).
pub fn parse_info(text: &str) -> (Table<u8, DualJobInfo>, LoadStat) {
    let mut st = stat(INFO_FILE);
    let mut t = Table::default();
    for (n, line) in s_lines(text, false) {
        st.rows += 1;
        let f: Vec<&str> = line.split(',').collect();
        let r = (|| {
            if f.len() < 7 {
                return Err("fewer than 7 columns".to_owned());
            }
            let i = DualJobInfo {
                id: col(&f, 0)?,
                base_job: col(&f, 2)?,
                expert_job: col(&f, 3)?,
                technical_job: col(&f, 4)?,
                chronicle_job: col(&f, 5)?,
            };
            Ok((i.id, i))
        })();
        put(&mut st, &mut t, n, r, Dup::LastWins);
    }
    keys(&mut st, &t);
    (t, st)
}

/// Line CSV with empty -> "0"; rows are appended per dual job id.
pub fn parse_skills(text: &str) -> (Table<u8, Vec<DualJobSkill>>, LoadStat) {
    let mut st = stat(SKILL_FILE);
    let mut t: Table<u8, Vec<DualJobSkill>> = Table::default();
    for (n, line) in s_lines(text, false) {
        st.rows += 1;
        let f: Vec<&str> = line.split(',').map(|s| if s.is_empty() { "0" } else { s }).collect();
        let r = (|| {
            col::<u8>(&f, 3)?; // skill job id: unused, but the row is dropped when it is not a byte
            let mut s = DualJobSkill { dual_job_id: col(&f, 0)?, skill_id: col(&f, 1)?, ..DualJobSkill::default() };
            for (k, l) in s.learn_level.iter_mut().enumerate() {
                *l = col(&f, 4 + k)?;
            }
            Ok::<_, String>(s)
        })();
        match r {
            Ok(s) => t.entry_or_default(s.dual_job_id).push(s),
            Err(e) => row_err(&mut st, n, e),
        }
    }
    keys(&mut st, &t);
    (t, st)
}
