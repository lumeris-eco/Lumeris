//! Rental (tamaire) packets.

use super::pkt;

/// Opens the rental list window (0x22B0).
pub fn list_ui() -> Vec<u8> {
    pkt(0x22B0, 2).data
}

/// Rental status (0x22B3).
pub fn rental(rent_due: i32, factor: i16, job_type: u8) -> Vec<u8> {
    let mut p = pkt(0x22B3, 10);
    p.put_i32_at(rent_due, 3);
    p.put_i16_at(factor, 7);
    p.put_u8_at(job_type, 9);
    p.data
}

/// Rental end (0x22B5): 0 expired, 1 terminated.
pub fn rental_terminate(reason: u8) -> Vec<u8> {
    let mut p = pkt(0x22B5, 3);
    p.put_u8_at(reason, 2);
    p.data
}

/// Rental price factor for the difference `diff` (sign ignored), computed in f32.
pub fn calc_factor(diff: i32) -> f32 {
    let d = diff.unsigned_abs();
    let mut f = 1.0f32;
    if (1..=5).contains(&d) {
        f = 0.99;
    }
    if (6..=10).contains(&d) {
        f = 0.97;
    }
    if (11..=15).contains(&d) {
        f = 0.95;
    }
    if (16..=20).contains(&d) {
        f = 0.90;
    }
    if (20..=105).contains(&d) {
        f = 0.90f32 - ((d / 5) as f32) * 0.05f32;
    }
    if (106..=109).contains(&d) {
        f = 0.02;
    }
    f
}

/// The rental factor field: `(1 - calc_factor(diff)) * 1000` in f32, truncated to i16.
pub fn factor_field(diff: i32) -> i16 {
    ((1.0f32 - calc_factor(diff)) * 1000.0f32) as i16
}

#[cfg(test)]
mod tests {
    use super::super::test_util::golden;
    use super::*;

    #[test]
    fn rental_vec() {
        golden(rental(0x6700_0000, 100, 2), "22 B3 00 67 00 00 00 00 64 02");
    }
    #[test]
    fn terminate_1() {
        golden(rental_terminate(1), "22 B5 01");
    }
    #[test]
    fn list_ui_vec() {
        golden(list_ui(), "22 B0");
    }
    #[test]
    fn calc_factor_table() {
        for (d, want) in [
            (0, 0),
            (1, 9),
            (5, 9),
            (6, 29),
            (10, 29),
            (11, 50),
            (15, 50),
            (16, 100),
            (19, 100),
            (20, 300),
            (24, 300),
            (25, 350),
            (50, 600),
            (100, 1100),
            (105, 1150),
            (106, 980),
            (109, 980),
            (110, 0),
            (-1, 9),
        ] {
            assert_eq!(factor_field(d), want, "diff {d}");
        }
    }
}
