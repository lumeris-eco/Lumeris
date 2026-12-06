//! Intel Rides: lends the caster's INT to the target.
//! Registered ids: 2296.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::buff;

/// Casting on oneself → -14.
pub fn try_cast(_w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d == Some(s) { -14 } else { 0 }
}

/// Applies "IntelRides" to `d` for `7.5 + 7.5 * lv` seconds (truncated to whole seconds), storing the caster's INT
/// in the `IntelRides_INT` variable. No BUFF_CHANGE is sent. No random draws.
// A non-PC caster applies nothing.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(int) = w.pc(s).map(|p| i32::from(p.int)) else {
        return;
    };
    let life = (15 * (i32::from(lv) + 1) / 2) * 1000;
    let mut b = buff(
        arg,
        "IntelRides",
        life,
        FnBehavior {
            start: Some(start),
            end: Some(end),
            ..Default::default()
        },
    );
    b.core.set_var("IntelRides_INT", int);
    additions::apply(w, d, b);
}

/// Adds the stored INT to `int_skill`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.int_skill, c.var("IntelRides_INT"));
}

/// Takes the stored INT back off `int_skill`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(
        w,
        a,
        |s| &mut s.int_skill,
        c.var("IntelRides_INT").wrapping_neg(),
    );
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 (caster INT 40) on the mob: int_skill +40 for 15 s; reverted; no draw.
    #[tokio::test(start_paused = true)]
    async fn intel_rides_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.int = 40;
        }
        assert_eq!(cast(&mut fx, 2296, 1, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("IntelRides", mob, 15_000)]);
        assert_eq!(status(&fx, mob).int_skill, 40);
        fx.t.advance(15_001).await;
        assert_eq!(status(&fx, mob).int_skill, 0);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2296 lv1");
    }

    /// lv 2: 22.5 s truncates to 22000 ms.
    #[test]
    fn intel_rides_lifetime_truncates() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2296, 2, pc, mob);
        assert_eq!(fx.trace(), [apply("IntelRides", mob, 22_000)]);
        assert_eq!(try_cast(&mut fx, 2296, 1, pc, pc), -14);
    }
}
