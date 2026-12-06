//! Numeric casts for the combat math: float to i32/i64 truncates toward zero (NaN or out of range gives `MIN`),
//! narrower and unsigned targets keep the low bits of that result, integer narrowing wraps. The only place in
//! `combat/damage`, `combat/additions`, `combat/skill_util.rs` and the definition crates where `as` may narrow a
//! value; the cast lints are denied everywhere else in those trees.
#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]

const I32_LIMIT: f64 = 2_147_483_648.0;
const I64_LIMIT: f64 = 9_223_372_036_854_775_808.0;

/// f32 to i32: truncation toward zero; NaN or out of range → `i32::MIN`.
pub fn cast_i32_f32(x: f32) -> i32 {
    cast_i32_f64(f64::from(x))
}

/// f64 to i32: truncation toward zero; NaN or out of range → `i32::MIN`.
pub fn cast_i32_f64(x: f64) -> i32 {
    if !(-I32_LIMIT..I32_LIMIT).contains(&x) { i32::MIN } else { x as i32 }
}

/// f32 to i16: the low 16 bits of [`cast_i32_f32`].
pub fn cast_i16_f32(x: f32) -> i16 {
    cast_i32_f32(x) as i16
}

/// f64 to i16: the low 16 bits of [`cast_i32_f64`].
pub fn cast_i16_f64(x: f64) -> i16 {
    cast_i32_f64(x) as i16
}

/// f32 to u16: the low 16 bits of [`cast_i32_f32`].
pub fn cast_u16_f32(x: f32) -> u16 {
    cast_i32_f32(x) as u16
}

/// f64 to u16: the low 16 bits of [`cast_i32_f64`].
pub fn cast_u16_f64(x: f64) -> u16 {
    cast_i32_f64(x) as u16
}

/// f32 to u32: a signed 64-bit truncation keeping the low 32 bits, so `-600.0` gives 0xFFFFFDA8 (negative values
/// wrap). NaN or out of the i64 range gives 0, the low bits of `i64::MIN`.
pub fn cast_u32_f32(x: f32) -> u32 {
    cast_u32_f64(f64::from(x))
}

/// f64 to u32, as [`cast_u32_f32`].
pub fn cast_u32_f64(x: f64) -> u32 {
    if !(-I64_LIMIT..I64_LIMIT).contains(&x) { 0 } else { (x as i64) as u32 }
}

/// f64 to i64: truncation toward zero; NaN or out of range → `i64::MIN`.
pub fn cast_i64_f64(x: f64) -> i64 {
    if !(-I64_LIMIT..I64_LIMIT).contains(&x) { i64::MIN } else { x as i64 }
}

/// i32 to i16, wrapping.
pub fn cast_i16(v: i32) -> i16 {
    v as i16
}

/// i32 to u16, wrapping.
pub fn cast_u16(v: i32) -> u16 {
    v as u16
}

/// i32 to u8, wrapping.
pub fn cast_u8(v: i32) -> u8 {
    v as u8
}

/// i32 to u32, wrapping.
pub fn cast_u32(v: i32) -> u32 {
    v as u32
}

/// u32 to i32, wrapping.
pub fn cast_i32_u32(v: u32) -> i32 {
    v as i32
}

/// i64 to i32, wrapping.
pub fn cast_i32_i64(v: i64) -> i32 {
    v as i32
}

/// u64 to i32, wrapping.
pub fn cast_i32_u64(v: u64) -> i32 {
    v as i32
}

/// u64 to u32, wrapping.
pub fn cast_u32_u64(v: u64) -> u32 {
    v as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_to_int_truncates_and_saturates_to_min() {
        assert_eq!(cast_i32_f32(-1.9), -1);
        assert_eq!(cast_i32_f32(2.9), 2);
        assert_eq!(cast_i32_f32(f32::NAN), i32::MIN);
        assert_eq!(cast_i32_f64(3e9), i32::MIN);
        assert_eq!(cast_i32_f64(-3e9), i32::MIN);
        assert_eq!(cast_i32_f64(2_147_483_647.0), i32::MAX);
        assert_eq!(cast_i16_f32(70000.0), 70000i32 as i16);
        assert_eq!(cast_u16_f32(-1.0), 0xFFFF);
    }

    /// Negative floats wrap through i64: `-600.0` gives 0xFFFFFDA8, not 0.
    #[test]
    fn float_to_uint_wraps_through_i64() {
        assert_eq!(cast_u32_f32(-600.0), 0xFFFF_FDA8);
        assert_eq!(cast_u32_f32(-100.0), 4_294_967_196);
        assert_eq!(cast_u32_f32(5e9), (5_000_000_000i64) as u32);
        assert_eq!(cast_u32_f32(f32::NAN), 0);
        assert_eq!(cast_u32_f64(1e30), 0);
    }

    #[test]
    fn int_narrowing_wraps() {
        assert_eq!(cast_i16(40000), -25536);
        assert_eq!(cast_u16(-1), 0xFFFF);
        assert_eq!(cast_u32(-1), u32::MAX);
        assert_eq!(cast_i32_u32(u32::MAX), -1);
        assert_eq!(cast_i32_i64(1 << 32), 0);
    }
}
