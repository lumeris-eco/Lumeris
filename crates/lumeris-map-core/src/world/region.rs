//! Map regions: the square cells actors are bucketed into for sight and area queries.

/// Twice the maximum sight range.
const REGION_DIAMETER: u32 = 16000;

/// Region id of a position: `x_part * 10000 + y_part`, each part `5000 ± min(|v| / REGION_DIAMETER, 4999)`.
pub fn get_region(x: f32, y: f32) -> u32 {
    let part = |v: f32| {
        let u = (v.abs() as u32 / REGION_DIAMETER).min(4999);
        if v < 0.0 { 5000 - u } else { 5000 + u }
    };
    part(x) * 10000 + part(y)
}

/// The 3×3 neighbourhood, scanned `for dy { for dx }`, with X step `x_step` (10000; 1000000 in the area queries,
/// intentional: there the left and right columns land on far-away regions, so only the centre column is found).
pub(crate) fn neighbours(region: u32, x_step: i64) -> impl Iterator<Item = u32> {
    (-1i64..=1).flat_map(move |dy| {
        (-1i64..=1).map(move |dx| (i64::from(region) + dx * x_step + dy) as u32)
    })
}
