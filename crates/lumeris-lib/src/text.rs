//! The process-wide client text encoding (UTF-8 by default,
//! Shift_JIS when `<clientEncoding>` says so).

use encoding_rs::{EncoderResult, Encoding, UTF_8};
use std::sync::OnceLock;

static CODEC: OnceLock<&'static Encoding> = OnceLock::new();

/// Set once at startup from config (e.g. "Shift_JIS", "utf-8"). Returns false for unknown labels.
pub fn set_client_encoding(label: &str) -> bool {
    match Encoding::for_label(label.as_bytes()) {
        Some(enc) => CODEC.set(enc).is_ok() || std::ptr::eq(*CODEC.get().unwrap(), enc),
        None => false,
    }
}

pub fn codec() -> &'static Encoding {
    CODEC.get().copied().unwrap_or(UTF_8)
}

/// Lossy decode: invalid bytes become U+FFFD, no BOM sniffing.
pub fn decode(bytes: &[u8]) -> String {
    decode_with(codec(), bytes)
}

pub fn decode_with(enc: &'static Encoding, bytes: &[u8]) -> String {
    enc.decode_without_bom_handling(bytes).0.into_owned()
}

/// Encode with unmappable chars as '?' (encoding_rs alone would emit `&#N;`).
pub fn encode(s: &str) -> Vec<u8> {
    encode_with(codec(), s)
}

pub fn encode_with(enc: &'static Encoding, s: &str) -> Vec<u8> {
    if enc == UTF_8 {
        return s.as_bytes().to_vec();
    }
    let mut encoder = enc.new_encoder();
    let mut out = Vec::with_capacity(s.len() * 2 + 8);
    let mut src = s;
    loop {
        let need = encoder
            .max_buffer_length_from_utf8_without_replacement(src.len())
            .unwrap_or(src.len() * 4 + 16);
        out.reserve(need);
        let (res, read) = encoder.encode_from_utf8_to_vec_without_replacement(src, &mut out, true);
        src = &src[read..];
        match res {
            EncoderResult::InputEmpty => return out,
            EncoderResult::OutputFull => continue,
            EncoderResult::Unmappable(_) => out.push(b'?'),
        }
    }
}

/// `encode_with(enc, s)` cut at a character boundary to at most `max` bytes, so a u8 length prefix equals the
/// bytes written (a length past 255 would wrap the prefix and desync the packet).
pub fn encode_max_with(enc: &'static Encoding, s: &str, max: usize) -> Vec<u8> {
    let all = encode_with(enc, s);
    if all.len() <= max {
        return all;
    }
    let mut out = Vec::with_capacity(max);
    let mut c8 = [0u8; 4];
    for c in s.chars() {
        let e = encode_with(enc, c.encode_utf8(&mut c8));
        if out.len() + e.len() > max {
            break;
        }
        out.extend_from_slice(&e);
    }
    out
}

pub fn encode_max(s: &str, max: usize) -> Vec<u8> {
    encode_max_with(codec(), s, max)
}

/// Encoded `s` plus a trailing NUL for a u8-length-prefixed field: at most 254 bytes of text + NUL.
pub fn encode_lp(s: &str) -> Vec<u8> {
    let mut b = encode_max(s, 254);
    b.push(0);
    b
}

/// ASCII decode: bytes >= 0x80 become '?'.
pub fn ascii(b: &[u8]) -> String {
    b.iter().map(|&c| if c < 0x80 { c as char } else { '?' }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use encoding_rs::SHIFT_JIS;

    #[test]
    fn shift_jis_roundtrip() {
        let b = encode_with(SHIFT_JIS, "エミル");
        assert_eq!(b, [0x83, 0x47, 0x83, 0x7e, 0x83, 0x8b]);
        assert_eq!(decode_with(SHIFT_JIS, &b), "エミル");
    }

    #[test]
    fn encode_max_cuts_at_char_boundary() {
        // 2-byte SJIS chars: 255 bytes would split one, so 254.
        assert_eq!(encode_max_with(SHIFT_JIS, &"エ".repeat(200), 255).len(), 254);
        // 3-byte UTF-8 chars: 254 -> 252, still valid UTF-8.
        let b = encode_max_with(UTF_8, &"あ".repeat(100), 254);
        assert_eq!(b.len(), 252);
        assert!(std::str::from_utf8(&b).is_ok());
        assert_eq!(encode_max_with(UTF_8, "abc", 254), b"abc");
        let lp = encode_lp(&"x".repeat(300));
        assert_eq!((lp.len(), lp[253], lp[254]), (255, b'x', 0));
    }

    #[test]
    fn unmappable_becomes_question_mark() {
        assert_eq!(encode_with(SHIFT_JIS, "a😀b"), b"a?b");
    }
}
