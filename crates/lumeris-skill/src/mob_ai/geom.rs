//! The mob AI facing direction `get_dir`. It keeps y as is; the map's own direction helper negates y.

use lumeris_map_core::combat::numcast::{cast_i32_f64, cast_u16};
use lumeris_map_core::world::spatial::get_length_d;

/// The facing in degrees of the vector `(x, y)`.
// intentional (client-visible): the zero vector gives NaN, which `cast_i32_f64` turns into `i32::MIN`, and
// `cast_u16(360.wrapping_sub(i32::MIN))` = 360
pub fn get_dir(x: i16, y: i16) -> u16 {
    let len = get_length_d(0, 0, x, y);
    let degree = cast_i32_f64((f64::from(y) / len).acos() / std::f64::consts::PI * 180.0);
    if x < 0 { cast_u16(degree) } else { cast_u16(360i32.wrapping_sub(degree)) }
}

/// `a - b` of two positions, wrapping in i16.
pub fn sub16(a: i16, b: i16) -> i16 {
    a.wrapping_sub(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Known directions of `get_dir`.
    #[test]
    fn tv1_get_dir() {
        let v = [
            ((0, 0), 360),
            ((0, 100), 360),
            ((0, -100), 180),
            ((100, 0), 270),
            ((-100, 0), 90),
            ((100, 100), 315),
            ((-100, -100), 135),
            ((30, -40), 217),
            ((-1, 1000), 0),
        ];
        for ((x, y), d) in v {
            assert_eq!(get_dir(x, y), d, "get_dir({x}, {y})");
        }
    }
}
