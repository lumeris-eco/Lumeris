//! `skill.skills` codec: an i32 count, then `(skill_id: i32, level: u8)` entries, little-endian, in write order.
//! Which skill maps are written and in what order (and the `no_save` filter) is the caller's job
//! (`CharSave::capture`).

use super::{BadBlob, MAX_BLOB, Reader};

const MAX_SKILLS: usize = 10_000;

pub fn encode(skills: &[(u32, u8)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + skills.len() * 5);
    out.extend_from_slice(&(skills.len() as i32).to_le_bytes());
    for (id, lv) in skills {
        out.extend_from_slice(&id.to_le_bytes());
        out.push(*lv);
    }
    out
}

/// Trailing bytes are ignored.
pub fn decode(buf: &[u8]) -> Result<Vec<(u32, u8)>, BadBlob> {
    if buf.len() > MAX_BLOB {
        return Err(BadBlob("blob over 16 MiB"));
    }
    let mut r = Reader(buf);
    let n = r.len(MAX_SKILLS, 5)?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let id = r.i32()? as u32;
        out.push((id, r.u8()?));
    }
    Ok(out)
}
