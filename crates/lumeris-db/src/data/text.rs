//! Text decoding for data files: BOM detection, U+FFFD replacement, and line splitting.

use std::borrow::Cow;

use encoding_rs::Encoding;

/// A UTF-8/UTF-16 BOM overrides `enc` and is stripped; invalid bytes become U+FFFD.
pub fn decode_text<'a>(bytes: &'a [u8], enc: &'static Encoding) -> Cow<'a, str> {
    enc.decode(bytes).0
}

/// Splits on the terminators `\r\n`, `\n`, `\r`; a final terminator adds no empty line.
pub fn read_lines(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let Some(i) = rest.find(['\r', '\n']) else {
            return Some(std::mem::take(&mut rest));
        };
        let line = &rest[..i];
        let skip = if rest[i..].starts_with("\r\n") { 2 } else { 1 };
        rest = &rest[i + skip..];
        Some(line)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use encoding_rs::UTF_8;

    #[test]
    fn t16a_read_lines() {
        let v = |s| read_lines(s).collect::<Vec<_>>();
        assert_eq!(v("a\r\nb\rc\n"), ["a", "b", "c"]);
        assert_eq!(v("a\n"), ["a"]);
        assert!(v("").is_empty());
        assert_eq!(v("\n\n"), ["", ""]);
        assert_eq!(v("a\r\n\r\nb"), ["a", "", "b"]);
    }

    #[test]
    fn t16b_decode_text() {
        assert_eq!(decode_text(b"\xEF\xBB\xBF#x", UTF_8), "#x");
        assert_eq!(decode_text(b"\xFF\xFEa\x00", UTF_8), "a");
        assert_eq!(decode_text(b"a\x96b", UTF_8), "a\u{FFFD}b");
    }
}
