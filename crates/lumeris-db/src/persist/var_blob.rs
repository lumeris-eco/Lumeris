//! `cvar.values` / `avar.values` codec: ints, masks and strings, each as an i32 count followed by entries;
//! strings are an i32 byte length plus UTF-8 bytes, all little-endian.

use std::collections::BTreeMap;

use super::{BadBlob, MAX_BLOB, Reader};

const MAX_ENTRIES: usize = 100_000;
const MAX_STR: usize = 64 << 10;

/// One char's `C*` holders or one account's `A*` holders. `BTreeMap` keeps the blob deterministic;
/// no reader depends on entry order.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VarBlob {
    pub ints: BTreeMap<String, i32>,
    /// raw value of each [`BitMask`](crate::bitmask::BitMask)
    pub masks: BTreeMap<String, i32>,
    pub strs: BTreeMap<String, String>,
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    // a key/value longer than `i32::MAX` bytes cannot exist in memory next to the rest of a pc
    out.extend_from_slice(&(s.len() as i32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn get_str(r: &mut Reader) -> Result<String, BadBlob> {
    let n = r.len(MAX_STR, 1)?;
    // invalid UTF-8 is replaced with U+FFFD rather than rejected
    Ok(String::from_utf8_lossy(r.bytes(n)?).into_owned())
}

impl VarBlob {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for m in [&self.ints, &self.masks] {
            out.extend_from_slice(&(m.len() as i32).to_le_bytes());
            for (k, v) in m {
                put_str(&mut out, k);
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        out.extend_from_slice(&(self.strs.len() as i32).to_le_bytes());
        for (k, v) in &self.strs {
            put_str(&mut out, k);
            put_str(&mut out, v);
        }
        out
    }

    /// A duplicate key keeps the last value; trailing bytes are ignored.
    pub fn decode(buf: &[u8]) -> Result<Self, BadBlob> {
        if buf.len() > MAX_BLOB {
            return Err(BadBlob("blob over 16 MiB"));
        }
        let mut r = Reader(buf);
        let mut v = VarBlob::default();
        // each entry is at least two i32s
        for m in [&mut v.ints, &mut v.masks] {
            for _ in 0..r.len(MAX_ENTRIES, 8)? {
                let k = get_str(&mut r)?;
                m.insert(k, r.i32()?);
            }
        }
        for _ in 0..r.len(MAX_ENTRIES, 8)? {
            let k = get_str(&mut r)?;
            let s = get_str(&mut r)?;
            v.strs.insert(k, s);
        }
        Ok(v)
    }
}
