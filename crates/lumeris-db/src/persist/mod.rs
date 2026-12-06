//! Character persistence: plain rows (`rows`), the var/skill blob codecs, and hydration.
//! Nothing here imports `actor` or `GameData` except `hydrate`.

pub mod hydrate;
pub mod rows;
pub mod skill_blob;
pub mod var_blob;

pub use rows::*;
pub use var_blob::VarBlob;

/// A var/skill blob that does not decode. The whole load is refused; nothing partially read is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("bad blob: {0}")]
pub struct BadBlob(pub &'static str);

/// Largest blob accepted when reading a bytea column.
pub const MAX_BLOB: usize = 16 << 20;

/// Bounds-checked little-endian reader.
pub(crate) struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], BadBlob> {
        if n > self.0.len() {
            return Err(BadBlob("truncated"));
        }
        let (h, t) = self.0.split_at(n);
        self.0 = t;
        Ok(h)
    }

    pub fn i32(&mut self) -> Result<i32, BadBlob> {
        let b = self.bytes(4)?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn u8(&mut self) -> Result<u8, BadBlob> {
        Ok(self.bytes(1)?[0])
    }

    /// A count or length: non-negative, at most `cap`, and at most `left / min_size` so nothing is
    /// allocated for bytes that are not there.
    pub fn len(&mut self, cap: usize, min_size: usize) -> Result<usize, BadBlob> {
        let n = usize::try_from(self.i32()?).map_err(|_| BadBlob("negative count"))?;
        if n > cap {
            return Err(BadBlob("count over cap"));
        }
        if n.saturating_mul(min_size) > self.0.len() {
            return Err(BadBlob("truncated"));
        }
        Ok(n)
    }
}
