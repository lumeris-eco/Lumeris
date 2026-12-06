//! `DataRoot`: read-only access to the game data directory. Paths look like `"DB/x.csv"`, relative to the
//! server working directory. Lookups are case-insensitive and listings are sorted the same way on every platform.

use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Refuse files over 64 MiB (largest shipped file is `MapInfo.zip`, 14.8 MB).
pub const MAX_FILE_BYTES: u64 = 64 << 20;
/// Guardrail for `search`: no shipped directory comes close.
const MAX_DIR_ENTRIES: usize = 100_000;
const MAX_DEPTH: usize = 16;

#[derive(Debug, Clone)]
pub struct DataRoot {
    base: PathBuf,
}

/// Simple (1:1) upper-case mapping like the NTFS upcase table: `ß` stays `ß` instead of becoming `SS`.
fn up(c: char) -> char {
    let mut u = c.to_uppercase();
    match (u.next(), u.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

/// NTFS directory order: ordinal compare of the upper-cased names.
pub fn ntfs_cmp(a: &str, b: &str) -> Ordering {
    a.chars().map(up).cmp(b.chars().map(up))
}

fn eq_ci(a: &str, b: &str) -> bool {
    ntfs_cmp(a, b) == Ordering::Equal
}

/// File-name wildcard: `*` any run, `?` one char, case-insensitive.
pub fn glob_match(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().map(up).collect();
    let n: Vec<char> = name.chars().map(up).collect();
    // Iterative wildcard match with single backtrack point: O(p * n), no recursion.
    let (mut pi, mut ni, mut star, mut mark) = (0, 0, None, 0);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|&c| c == '*')
}

/// Split a relative data path into components: `/` or `\` separate, `./` and empty parts are dropped.
/// Absolute paths, drive letters (`:`) and `..` are rejected, so no path escapes the data root.
fn components(rel: &str) -> io::Result<Vec<&str>> {
    let bad = || io::Error::new(io::ErrorKind::InvalidInput, format!("bad data path {rel:?}"));
    if rel.starts_with(['/', '\\']) || rel.contains(':') {
        return Err(bad());
    }
    let parts: Vec<&str> = rel.split(['/', '\\']).filter(|c| !c.is_empty() && *c != ".").collect();
    if parts.contains(&"..") {
        return Err(bad());
    }
    Ok(parts)
}

/// Directory entries as (name, is_dir), NTFS order. Symlinks are not followed into directories.
fn list(dir: &Path) -> io::Result<Vec<(String, bool)>> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir)? {
        let e = e?;
        let Ok(name) = e.file_name().into_string() else { continue };
        out.push((name, e.file_type()?.is_dir()));
        if out.len() > MAX_DIR_ENTRIES {
            return Err(io::Error::other(format!("{}: more than {MAX_DIR_ENTRIES} entries", dir.display())));
        }
    }
    out.sort_by(|a, b| ntfs_cmp(&a.0, &b.0));
    Ok(out)
}

impl DataRoot {
    pub fn new(base: impl Into<PathBuf>) -> Self {
        Self { base: base.into() }
    }

    pub fn base(&self) -> &Path {
        &self.base
    }

    /// Each component matched exactly first, else case-insensitively, the first in NTFS order.
    pub fn resolve(&self, rel: &str) -> io::Result<PathBuf> {
        let mut path = self.base.clone();
        for c in components(rel)? {
            // Compare against the listing, not `exists()`: the default Mac file system is case-insensitive itself.
            let entries = list(&path)?;
            let found = entries.iter().find(|(n, _)| n == c).or_else(|| entries.iter().find(|(n, _)| eq_ci(n, c)));
            match found {
                Some((n, _)) => path.push(n),
                None => {
                    return Err(io::Error::new(io::ErrorKind::NotFound, format!("{rel}: not found")));
                }
            }
        }
        Ok(path)
    }

    /// `resolve` + read, refusing files over [`MAX_FILE_BYTES`].
    pub fn read(&self, rel: &str) -> io::Result<Vec<u8>> {
        use io::Read;
        let f = fs::File::open(self.resolve(rel)?)?;
        let mut buf = Vec::new();
        f.take(MAX_FILE_BYTES + 1).read_to_end(&mut buf)?;
        if buf.len() as u64 > MAX_FILE_BYTES {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("{rel}: larger than 64 MiB")));
        }
        Ok(buf)
    }

    pub fn exists(&self, rel: &str) -> bool {
        self.resolve(rel).is_ok()
    }

    /// Files under `dir` matching `pattern`, optionally recursive: root-relative paths with `/`, NTFS order, a
    /// directory's files before its sub-directories. The returned prefix is `dir` as given, the names as on disk.
    /// A missing directory is `Err(NotFound)`; callers decide whether that is fatal.
    pub fn search(&self, dir: &str, pattern: &str, recurse: bool) -> io::Result<Vec<String>> {
        let prefix = components(dir)?.join("/");
        let mut out = Vec::new();
        self.search_in(&self.resolve(dir)?, &prefix, pattern, recurse, 0, &mut out)?;
        Ok(out)
    }

    fn search_in(
        &self,
        abs: &Path,
        rel: &str,
        pattern: &str,
        recurse: bool,
        depth: usize,
        out: &mut Vec<String>,
    ) -> io::Result<()> {
        if depth > MAX_DEPTH {
            return Err(io::Error::other(format!("{rel}: directories nested deeper than {MAX_DEPTH}")));
        }
        let entries = list(abs)?;
        let join = |n: &str| if rel.is_empty() { n.to_owned() } else { format!("{rel}/{n}") };
        out.extend(entries.iter().filter(|(n, d)| !d && glob_match(pattern, n)).map(|(n, _)| join(n)));
        if recurse {
            for (n, _) in entries.iter().filter(|(_, d)| *d) {
                self.search_in(&abs.join(n), &join(n), pattern, true, depth + 1, out)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob() {
        assert!(glob_match("item*.csv", "item.csv"));
        assert!(glob_match("item*.csv", "ITEM7.CSV"));
        assert!(!glob_match("item*.csv", "item.csv.bak"));
        assert!(glob_match("*.xml", "a.xml"));
        assert!(glob_match("?b*", "ab"));
        assert!(!glob_match("?b*", "b"));
        assert!(glob_match("*", ""));
        assert!(glob_match("?.csv", "ß.csv"));
        assert!(!glob_match("SS.csv", "ß.csv"));
    }

    #[test]
    fn ntfs_order() {
        let mut v = vec!["item_transform.csv", "item2.csv", "item.csv", "Item10.csv"];
        v.sort_by(|a, b| ntfs_cmp(a, b));
        // '.' (2E) < '1' (31) < '2' < '_' (5F)
        assert_eq!(v, ["item.csv", "Item10.csv", "item2.csv", "item_transform.csv"]);
    }

    #[test]
    fn rejects_escapes() {
        let r = DataRoot::new("/nonexistent");
        for p in ["DB/../x", "/etc/passwd", "C:/x", "\\x"] {
            assert_eq!(r.resolve(p).unwrap_err().kind(), io::ErrorKind::InvalidInput, "{p}");
        }
    }
}
