//! Strict scalar parsing for data-file fields. Each parser accepts only the spellings its doc lists and rejects
//! everything else, so a malformed row is skipped instead of half-read.

/// Trims the white space allowed around a number: U+0009-U+000D and U+0020 (not U+3000).
fn dn_trim(s: &str) -> &str {
    s.trim_matches(|c| matches!(c, '\t'..='\r' | ' '))
}

/// Integer `T`: surrounding white space, one optional sign, ASCII digits, value in range of `T`.
/// `"-0"` is accepted for unsigned types.
pub fn parse_int<T: TryFrom<i128>>(s: &str) -> Option<T> {
    let s = dn_trim(s);
    let (neg, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut v: i128 = 0;
    for b in digits.bytes() {
        // Leading zeros keep v small; anything past i64 range is out of range for every target type anyway.
        v = v.checked_mul(10)?.checked_add(i128::from(b - b'0'))?;
        if v > i128::from(u64::MAX) {
            return None;
        }
    }
    T::try_from(if neg { -v } else { v }).ok()
}

fn float_ok(s: &str) -> bool {
    // `str::parse` also takes "inf", "infinity", "nan" in any case; only the exact symbols the caller matches
    // (`Infinity`, `-Infinity`, `NaN`) are allowed.
    !s.bytes().any(|b| b.is_ascii_alphabetic() && b != b'e' && b != b'E')
}

/// f64 with `.` as decimal separator; a finite literal that overflows to infinity is rejected.
pub fn parse_f64(s: &str) -> Option<f64> {
    let s = dn_trim(s);
    match s {
        "Infinity" | "+Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        "NaN" => Some(f64::NAN),
        _ if float_ok(s) => s.parse().ok().filter(|v: &f64| v.is_finite()),
        _ => None,
    }
}

/// f32: parsed as f64, then cast; a finite value that overflows f32 to infinity is rejected.
pub fn parse_f32(s: &str) -> Option<f32> {
    let d = parse_f64(s)?;
    let f = d as f32;
    (f.is_finite() || !d.is_finite()).then_some(f)
}

/// `true`/`false` in any case, surrounding white space (and NULs) allowed.
pub fn parse_bool(s: &str) -> Option<bool> {
    let s = s.trim_matches(|c: char| c.is_whitespace() || c == '\0');
    if s.eq_ignore_ascii_case("true") {
        Some(true)
    } else if s.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}

/// Enum field for an i32-backed enum whose value = index in `names`: trimmed; a leading digit/sign means one
/// i32 (any value, in range or not); otherwise a comma list of case-sensitive names whose values are OR-ed together.
pub fn enum_parse(s: &str, names: &[&str]) -> Option<i32> {
    let s = s.trim();
    if s.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+') {
        return parse_int(s);
    }
    s.split(',').try_fold(0i32, |acc, part| {
        let i = names.iter().position(|n| *n == part.trim())?;
        Some(acc | i32::try_from(i).ok()?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(parse_int::<i32>(" 5 "), Some(5));
        assert_eq!(parse_int::<i32>("+5"), Some(5));
        assert_eq!(parse_int::<u32>("-0"), Some(0));
        for bad in ["5.0", "", "\u{3000}5", "0x10", "-", "+", "1 2"] {
            assert_eq!(parse_int::<i32>(bad), None, "{bad:?}");
        }
        assert_eq!(parse_int::<u32>("4294967296"), None);
        assert_eq!(parse_int::<u32>("4294967295"), Some(u32::MAX));
        assert_eq!(parse_int::<u32>("-1"), None);
        assert_eq!(parse_int::<i16>("-32768"), Some(i16::MIN));
        assert_eq!(parse_int::<u8>("00000000000000000000000255"), Some(255));
        assert_eq!(parse_int::<u64>("99999999999999999999999"), None);
        assert_eq!(parse_f32("0.15"), Some(0.15));
        assert_eq!(parse_f32(" 1e2 "), Some(100.0));
        assert_eq!(parse_f32("inf"), None);
        assert_eq!(parse_f32("nan"), None);
        assert_eq!(parse_f32("Infinity"), Some(f32::INFINITY));
        assert_eq!(parse_f32("1e39"), None);
        assert_eq!(parse_f64("1e39"), Some(1e39));
        assert_eq!(parse_f64("1e400"), None);
        assert_eq!(parse_f64("-.5"), Some(-0.5));
        assert_eq!(parse_bool("True"), Some(true));
        assert_eq!(parse_bool(" false "), Some(false));
        assert_eq!(parse_bool("1"), None);
    }

    #[test]
    fn enum_parse_as_expected() {
        let names = ["A", "B", "C", "D"];
        assert_eq!(enum_parse("C", &names), Some(2));
        assert_eq!(enum_parse("B, C", &names), Some(3));
        assert_eq!(enum_parse("c", &names), None);
        assert_eq!(enum_parse("77", &names), Some(77));
        assert_eq!(enum_parse("-1", &names), Some(-1));
    }
}
