//! Per-AI random numbers: exclusive `[a, b)`, `a >= b` → `a`, one draw per call, its own splitmix64 stream seeded
//! at `start`, never touching the world RNG. Only the distribution and the draw order matter, so any seed source
//! works. Under testkit a scripted queue pins the values.

#[cfg(any(test, feature = "testkit"))]
use std::collections::VecDeque;

#[derive(Debug, Default)]
pub struct AiRng {
    /// `None` for an AI never started.
    state: Option<u64>,
    #[cfg(any(test, feature = "testkit"))]
    pub script: VecDeque<i32>,
    /// Logged `(a, b)` of every scripted draw; `(0, 0)` marks `next_f64`.
    #[cfg(any(test, feature = "testkit"))]
    pub log: Vec<(i32, i32)>,
}

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// The splitmix64 output mix.
pub fn splitmix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl AiRng {
    pub fn is_seeded(&self) -> bool {
        self.state.is_some()
    }

    /// Seeds the stream; a test script survives the reseed.
    pub fn seed(&mut self, seed: u64) {
        self.state = Some(seed);
    }

    fn next_u64(&mut self) -> u64 {
        let s = self.state.unwrap_or(0).wrapping_add(GOLDEN);
        self.state = Some(s);
        splitmix64(s)
    }

    #[cfg(any(test, feature = "testkit"))]
    fn scripted(&mut self, a: i32, b: i32) -> Option<i32> {
        let v = self.script.pop_front()?;
        self.log.push((a, b));
        Some(v)
    }

    #[cfg(not(any(test, feature = "testkit")))]
    fn scripted(&mut self, _: i32, _: i32) -> Option<i32> {
        None
    }

    /// A value in `[a, b)`; `a` when `a >= b`.
    pub fn next(&mut self, a: i32, b: i32) -> i32 {
        if let Some(v) = self.scripted(a, b) {
            debug_assert!(v == a || (a..b).contains(&v), "ai_rng({a}, {b}): scripted {v} out of range");
            return v;
        }
        let r = self.next_u64();
        if b <= a {
            return a;
        }
        let span = (i64::from(b) - i64::from(a)) as u64;
        // multiply-shift keeps the result below `span`
        a.wrapping_add(((u128::from(r) * u128::from(span)) >> 64) as i32)
    }

    /// A value in `[0, 1)`; a scripted value `v` reads as `v / 1000`.
    pub fn next_f64(&mut self) -> f64 {
        if let Some(v) = self.scripted(0, 0) {
            return f64::from(v) / 1000.0;
        }
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusive_and_degenerate() {
        let mut r = AiRng::default();
        r.seed(7);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..2000 {
            seen.insert(r.next(0, 4));
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert_eq!(r.next(5, 5), 5);
        assert_eq!(r.next(5, 2), 5);
        assert!((0.0..1.0).contains(&r.next_f64()));
    }
}
