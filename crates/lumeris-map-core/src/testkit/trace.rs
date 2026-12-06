//! Trace events of core entry points and the `todo_skill!` stub marker. A per-skill test
//! transcribes its catalogue entry into an expected `Vec<Tr>`; the numbers are typed from the catalogue text.
//! Events are recorded only under `cfg(any(test, feature = "testkit"))`; otherwise `trace!` evaluates nothing.

use lumeris_db::ids::ActorKey;

use crate::world::World;

/// One observable step of the damage, addition, movement, task or send machinery.
#[derive(Debug, Clone, PartialEq)]
pub enum Tr {
    /// The world RNG draw `rnd(a, b)` returned `v`.
    Draw { a: i32, b: i32, v: i32 },
    /// An area helper collected `n` actors around `center` within `r`.
    Area { center: (i16, i16), r: i32, n: usize },
    /// A physical attack over `n` targets; the last field is the number of the `physical_attack_*` variant used.
    Phys { n: usize, element: u8, atk_bonus: f32, def_type: u8, overload: u8 },
    /// A magic attack over `n` targets with MATK bonus `k`.
    Magic { n: usize, element: u8, k: f32 },
    /// A fixed-damage attack (`fix_attack_2`).
    Fix { dmg: i32 },
    /// An addition `name` applied to `target` with lifetime `life` ms.
    Apply { name: String, target: ActorKey, life: i32 },
    /// The addition `name` removed.
    Remove { name: String },
    /// A push back or jump back by `n` cells.
    PushBack { n: i32 },
    /// A task was started with its first due in ms.
    Task { name: String, due: i32 },
    /// Hate added to `mob` for `src`.
    Hate { mob: ActorKey, src: ActorKey, v: i32 },
    /// A packet with opcode `op` was queued.
    Send { op: u16 },
}

/// Records `f()` in `w.trace` under testkit; the closure is never called otherwise.
#[inline]
pub fn push(w: &mut World, f: impl FnOnce() -> Tr) {
    #[cfg(any(test, feature = "testkit"))]
    w.trace.push(f());
    #[cfg(not(any(test, feature = "testkit")))]
    let _ = (w, f);
}

/// `trace!(w, Tr::Fix { dmg })`: records a trace event under testkit.
#[macro_export]
macro_rules! trace {
    ($w:expr, $e:expr) => {
        $crate::testkit::trace::push($w, || $e)
    };
}

/// Body of a not yet implemented skill stub: logs once per site at `warn!`; the caller then returns its default.
#[macro_export]
macro_rules! todo_skill {
    ($r:expr) => {{
        static ONCE: ::std::sync::Once = ::std::sync::Once::new();
        ONCE.call_once(|| $crate::testkit::trace::todo_warn($r));
    }};
}

#[doc(hidden)]
pub fn todo_warn(r: &str) {
    tracing::warn!("todo_skill: {r} is not implemented yet");
}
