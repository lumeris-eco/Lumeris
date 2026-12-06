//! Experience, party and mob-delay helpers. The damage formulas live in `combat::damage`.

use crate::combat::numcast::cast_u32_f32;

/// Exp multiplier by level difference (mob level above the player's).
pub fn level_diff_reduction(diff: i32) -> f32 {
    match diff {
        25..=29 => 0.75,
        30..=34 => 0.5,
        35..=39 => 0.25,
        40.. => 0.1,
        _ => 1.0,
    }
}

/// Exp factor of a possession by level difference.
pub fn possession_exp_factor(diff: i32) -> f32 {
    match diff {
        101.. => 0.6,
        91.. => 0.5,
        61.. => 0.4,
        31.. => 0.3,
        -30.. => 0.1,
        -60.. => 0.005,
        -90.. => 0.001,
        -99.. => 0.0001,
        _ => 0.00001,
    }
}

/// Party exp bonus before the damage share: 1.2 + 0.3 per member when more than one.
pub fn party_bonus(n: usize) -> f32 {
    if n > 1 { 1.2 + 0.3 * n as f32 } else { 1.0 }
}

/// Party exp multiplier by the level spread of the members.
pub fn level_spread_factor(spread: i32) -> f32 {
    match spread {
        ..10 => 1.0,
        10..20 => 0.9,
        20..30 => 0.5,
        30..40 => 0.2,
        40..50 => 0.1,
        _ => 0.01,
    }
}

/// Trust value of a mob by level, 1..=5.
pub fn mob_trust_value(level: u8) -> u32 {
    match level {
        ..=20 => 1,
        21..=40 => 2,
        41..=60 => 3,
        61..=80 => 4,
        _ => 5,
    }
}

/// Mob attack delay (ms): `2000 - (1 - aspd/1000) as u32`, aspd capped at 960.
// intentional: the subtracted term is the truncated `1 - aspd/1000`, not a scaled delay, so the base stays near 2000.
pub fn mob_attack_delay(aspd: i32, two_handed: bool, perc: f32) -> u32 {
    let aspd = aspd.min(960);
    let mut delay = 2000u32.wrapping_sub(cast_u32_f32(1.0 - aspd as f32 / 1000.0));
    if two_handed {
        delay = cast_u32_f32(delay as f32 / 0.7);
    }
    if perc >= 1.0 {
        delay = cast_u32_f32(delay as f32 / perc);
    }
    delay
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_tables() {
        assert_eq!(level_diff_reduction(24), 1.0);
        assert_eq!(level_diff_reduction(40), 0.1);
        assert_eq!(possession_exp_factor(-100), 0.00001);
        assert_eq!(mob_trust_value(81), 5);
        assert_eq!(level_spread_factor(49), 0.1);
    }

    #[test]
    fn mob_delay_negative_aspd() {
        assert_eq!(mob_attack_delay(-1000, false, 0.0), 1998);
    }
}
