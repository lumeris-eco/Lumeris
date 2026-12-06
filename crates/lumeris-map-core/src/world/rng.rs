//! The game RNG: one shared stream in the world's `rng` field, drawn under the world lock in a fixed order.
//! Async code without the world lock uses `rand::rng()`.

use rand::{Rng, RngExt};

use crate::world::World;

#[cfg(any(test, feature = "testkit"))]
pub use script::{Draw, RngTest};

impl World {
    /// Random value in `a..=b`: INCLUSIVE of b, except b == i32::MAX stays exclusive; ONE draw always, also when
    /// a == b. a > b + 1 is invalid: a strict test script panics, the server returns a and warns (no panic
    /// reachable from data).
    #[track_caller]
    pub fn rnd(&mut self, a: i32, b: i32) -> i32 {
        // exclusive upper bound: b + 1, except at i32::MAX
        let hi = if b == i32::MAX { i64::from(b) } else { i64::from(b) + 1 };
        let lo = i64::from(a);
        // an empty range returns `a` but still consumes one draw
        let last = i32::try_from((hi - 1).max(lo)).unwrap_or(a);
        if lo > hi {
            #[cfg(any(test, feature = "testkit"))]
            if self.rng_test.strict {
                panic!("rnd({a}, {b}): lower bound > upper bound + 1 is invalid");
            }
            tracing::warn!("game_rng({a}, {b}): lower bound > upper bound + 1 is invalid");
        }
        #[cfg(any(test, feature = "testkit"))]
        if let Some(v) = self.rng_test.take(a, b, last) {
            return v;
        }
        let v = if lo >= hi {
            self.rng.next_u32();
            a
        } else {
            self.rng.random_range(a..=last)
        };
        #[cfg(any(test, feature = "testkit"))]
        self.rng_test.record(a, b, v);
        v
    }

    /// `rnd(0, n)`, inclusive.
    #[track_caller]
    pub fn rnd_max(&mut self, n: i32) -> i32 {
        self.rnd(0, n)
    }

    /// Random value in [0, i32::MAX).
    #[track_caller]
    pub fn rnd_full(&mut self) -> i32 {
        self.rnd(0, i32::MAX)
    }

    /// Random value in [0, 1). A scripted value `v` is read as an `rnd_full` result and returns `v / i32::MAX`
    /// (the inverse of `floor(f * i32::MAX)`); logged as `(0, i32::MAX)`.
    #[track_caller]
    pub fn rnd_f64(&mut self) -> f64 {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(v) = self.rng_test.take(0, i32::MAX, i32::MAX - 1) {
            return f64::from(v) / f64::from(i32::MAX);
        }
        let v: f64 = self.rng.random();
        #[cfg(any(test, feature = "testkit"))]
        self.rng_test.record(0, i32::MAX, (v * f64::from(i32::MAX)).floor().clamp(0.0, f64::from(i32::MAX - 1)) as i32);
        v
    }
}

/// Random value in `a..b` from a thread-local generator: upper bound EXCLUSIVE, outside the game RNG stream (its
/// values stay on the server). `b <= a` returns `a`.
pub fn local_rnd(a: i32, b: i32) -> i32 {
    #[cfg(any(test, feature = "testkit"))]
    if let Some(v) = LOCAL.with(|q| q.borrow_mut().pop_front()) {
        return v;
    }
    if b <= a {
        return a;
    }
    rand::rng().random_range(a..b)
}

#[cfg(any(test, feature = "testkit"))]
thread_local! {
    /// Scripted values of [`local_rnd`] in tests (FIFO; empty = real draws).
    pub static LOCAL: std::cell::RefCell<std::collections::VecDeque<i32>> =
        const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

#[cfg(any(test, feature = "testkit"))]
mod script {
    use std::collections::VecDeque;
    use std::panic::Location;

    /// One game RNG call: the `(a, b)` arguments, the value returned and the calling site.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Draw {
        pub a: i32,
        pub b: i32,
        pub v: i32,
        pub at: &'static Location<'static>,
    }

    /// Scripted RNG: `script` values are returned verbatim, one per call; `strict` panics on an empty
    /// queue or a value outside `[a, b]`. Every draw, scripted or not, is logged.
    #[derive(Debug, Default)]
    pub struct RngTest {
        pub script: VecDeque<i32>,
        pub log: Vec<Draw>,
        pub strict: bool,
    }

    impl RngTest {
        /// Strict mode with `values` queued.
        pub fn strict(values: impl IntoIterator<Item = i32>) -> Self {
            Self { script: values.into_iter().collect(), log: Vec::new(), strict: true }
        }

        /// The logged `(a, b)` arguments in call order.
        pub fn args(&self) -> Vec<(i32, i32)> {
            self.log.iter().map(|d| (d.a, d.b)).collect()
        }

        #[track_caller]
        pub(super) fn take(&mut self, a: i32, b: i32, last: i32) -> Option<i32> {
            let Some(v) = self.script.pop_front() else {
                assert!(!self.strict, "rnd({a}, {b}) at {}: scripted RNG queue is empty", Location::caller());
                return None;
            };
            if self.strict && !(a..=last).contains(&v) {
                panic!("rnd({a}, {b}) at {}: scripted {v} is outside [{a}, {last}]", Location::caller());
            }
            self.record(a, b, v);
            Some(v)
        }

        #[track_caller]
        pub(super) fn record(&mut self, a: i32, b: i32, v: i32) {
            self.log.push(Draw { a, b, v, at: Location::caller() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn world() -> World {
        let mut w = World::new();
        w.rng = StdRng::seed_from_u64(1);
        w
    }

    /// `rnd(a, b)` reaches both ends and `rnd(a, a)` still consumes one draw.
    #[test]
    fn inclusive_and_one_draw() {
        let mut w = world();
        let seen: std::collections::BTreeSet<i32> = (0..2000).map(|_| w.rnd(0, 3)).collect();
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![0, 1, 2, 3]);

        let (mut a, mut b) = (world(), world());
        assert_eq!(a.rnd(5, 5), 5);
        b.rng.next_u32();
        assert_eq!(a.rng.next_u32(), b.rng.next_u32());
        // a == b + 1: the range is empty, returns a, one draw
        assert_eq!(a.rnd(5, 4), 5);
        b.rng.next_u32();
        assert_eq!(a.rng.next_u32(), b.rng.next_u32());
    }

    #[test]
    fn max_stays_exclusive() {
        let mut w = world();
        w.rng_test = RngTest::strict([i32::MAX - 1]);
        assert_eq!(w.rnd_full(), i32::MAX - 1);
        w.rng_test = RngTest::strict([i32::MAX]);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w.rnd(0, i32::MAX)));
        assert!(r.is_err());
        let mut w = world();
        assert_eq!(w.rnd(i32::MAX, i32::MAX), i32::MAX);
        assert!((0..1000).all(|_| w.rnd(i32::MAX - 1, i32::MAX) == i32::MAX - 1));
    }

    #[test]
    fn rnd_max_is_inclusive() {
        let mut w = world();
        w.rng_test = RngTest::strict([7]);
        assert_eq!(w.rnd_max(7), 7);
        assert_eq!(w.rng_test.args(), vec![(0, 7)]);
    }

    #[test]
    fn script_returns_verbatim_and_logs_sites() {
        let mut w = world();
        w.rng_test = RngTest::strict([3, 0, 99]);
        let line = line!() + 1;
        let v = [w.rnd(0, 3), w.rnd(0, 0), w.rnd(1, 100)];
        assert_eq!(v, [3, 0, 99]);
        assert!(w.rng_test.script.is_empty());
        assert_eq!(w.rng_test.args(), vec![(0, 3), (0, 0), (1, 100)]);
        assert!(w.rng_test.log.iter().all(|d| d.at.file().ends_with("rng.rs") && d.at.line() == line));
    }

    #[test]
    #[should_panic(expected = "queue is empty")]
    fn strict_empty_queue_panics() {
        let mut w = world();
        w.rng_test = RngTest::strict([]);
        w.rnd(0, 1);
    }

    #[test]
    #[should_panic(expected = "outside")]
    fn strict_out_of_bounds_panics() {
        let mut w = world();
        w.rng_test = RngTest::strict([101]);
        w.rnd(1, 100);
    }

    #[test]
    #[should_panic(expected = "is invalid")]
    fn strict_inverted_bounds_panics() {
        let mut w = world();
        w.rng_test = RngTest::strict([0]);
        w.rnd(5, 3);
    }

    #[test]
    fn unscripted_draws_are_logged() {
        let mut w = world();
        let v = w.rnd(10, 20);
        let f = w.rnd_f64();
        assert!((10..=20).contains(&v) && (0.0..1.0).contains(&f));
        assert_eq!(w.rng_test.args(), vec![(10, 20), (0, i32::MAX)]);
        w.rng_test = RngTest::strict([i32::MAX / 2]);
        assert!((w.rnd_f64() - 0.5).abs() < 1e-6);
    }
}
