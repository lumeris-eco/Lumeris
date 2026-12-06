//! `effect.ssp` reader: a header of u32 record offsets (0 ends it), then 728-byte records, little-endian.

use super::SkillData;

/// At most this many header offsets are scanned.
const MAX_HEADER: usize = 30_000;
const RECORD: usize = 728;

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}

fn i32_at(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// UTF-16LE field cut at the first U+0000; lone surrogates become U+FFFD.
/// A field without NUL is used whole.
fn utf16(b: &[u8]) -> String {
    let units: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&u| u != 0).collect();
    String::from_utf16_lossy(&units)
}

/// Every record in header order (id 0 skipped), plus the number of bad offsets.
/// An offset past the end skips only that record; the rest still loads.
pub fn parse_ssp(b: &[u8]) -> (Vec<SkillData>, u32) {
    let mut out = Vec::new();
    let mut bad = 0;
    let offsets = b.chunks_exact(4).take(MAX_HEADER).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]));
    for off in offsets.take_while(|&o| o != 0) {
        let Some(r) = usize::try_from(off).ok().and_then(|o| b.get(o..o.checked_add(RECORD)?)) else {
            bad += 1;
            continue;
        };
        let id = u16_at(r, 0);
        if id == 0 {
            continue;
        }
        out.push(SkillData {
            id: u32::from(id),
            name: utf16(&r[4..120]),
            cast_time: i32_at(r, 120),
            delay: i32_at(r, 124),
            single_cd: i32_at(r, 128),
            active: r[644] == 1,
            max_lv: r[645],
            lv: r[646],
            mp: u16_at(r, 648),
            sp: u16_at(r, 650),
            ep: u16_at(r, 652),
            range: r[654] as i8,
            target: r[655],
            target2: r[656],
            effect_range: r[657],
            equip_flag: i32_at(r, 658) as u32,
            flag: i32_at(r, 666) as u32,
            ..SkillData::default()
        });
    }
    (out, bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn sample() -> Vec<u8> {
        let mut b = vec![0u8; 16];
        b[0..4].copy_from_slice(&16u32.to_le_bytes());
        b[4..8].copy_from_slice(&(16 + RECORD as u32).to_le_bytes());
        b[8..12].copy_from_slice(&999_999u32.to_le_bytes());
        let mut r = vec![0u8; RECORD];
        r[0..2].copy_from_slice(&3001u16.to_le_bytes());
        for (i, u) in "魔法箭".encode_utf16().enumerate() {
            r[4 + 2 * i..6 + 2 * i].copy_from_slice(&u.to_le_bytes());
        }
        r[120..124].copy_from_slice(&800i32.to_le_bytes());
        r[644] = 1;
        r[646] = 1;
        r[654] = 0xFF;
        r[666..670].copy_from_slice(&50i32.to_le_bytes());
        b.extend_from_slice(&r);
        b.extend_from_slice(&[0u8; RECORD]); // id 0: skipped
        b
    }

    #[test]
    fn record_and_bad_offset() {
        let (v, bad) = parse_ssp(&sample());
        assert_eq!(bad, 1);
        assert_eq!(v.len(), 1);
        let s = &v[0];
        assert_eq!(
            (s.id, s.name.as_str(), s.cast_time, s.active, s.lv, s.range, s.flag),
            (3001, "魔法箭", 800, true, 1, -1, 50)
        );
        // a name without terminator: whole field
        let mut b = sample();
        b[16 + 4..16 + 120].fill(0x41);
        assert_eq!(parse_ssp(&b).0[0].name.chars().count(), 58);
    }

    /// Prefixes and bit flips never panic.
    #[test]
    fn prefixes_and_flips_never_panic() {
        let b = sample();
        for i in 0..=b.len() {
            let (v, _) = parse_ssp(&b[..i]);
            assert!(v.len() <= 1);
        }
        let mut x = 0x2545_F491_u32;
        for _ in 0..2000 {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            let mut m = b.clone();
            let i = x as usize % m.len();
            m[i] ^= 1 << (x >> 29);
            let _ = parse_ssp(&m);
        }
    }
}
