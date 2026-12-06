//! `LoadReport`: one row per loaded file, pinned by the whole-load golden test.

/// Counts of one loader over one file (or one folder, for folder loaders).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadStat {
    pub file: String,
    /// records reaching the row parser
    pub rows: u32,
    /// distinct keys kept
    pub keys: u32,
    pub dups: u32,
    pub errors: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadReport {
    pub stats: Vec<LoadStat>,
}

impl LoadReport {
    /// Records `stat` and logs it once (`warn!` when rows failed).
    pub fn push(&mut self, stat: LoadStat) {
        let LoadStat { file, rows, keys, dups, errors } = &stat;
        if *errors > 0 {
            tracing::warn!("{file}: {rows} rows, {keys} keys, {dups} dups, {errors} errors");
        } else {
            tracing::info!("{file}: {rows} rows, {keys} keys, {dups} dups");
        }
        self.stats.push(stat);
    }

    pub fn get(&self, file: &str) -> Option<&LoadStat> {
        self.stats.iter().find(|s| s.file == file)
    }
}
