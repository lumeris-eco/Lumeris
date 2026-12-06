//! Gunner skill 974: CQB, melee hit and avoid bonus.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const FIELDS: [(&str, Field); 2] =
    [("CQB_hit_melee", |s| &mut s.hit_melee_skill), ("CQB_avoid_melee", |s| &mut s.avoid_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "CQB" on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, d, arg, "CQB", true, start, end);
}

/// Sets hit_melee_skill to `hit_melee + 2 + 2 * lv` and avoid_melee_skill to `avoid_melee + 2 + 3 * lv` (the totals
/// of the last `calc_status`).
// intentional: `=` folds the current total into the `_skill` field (client-visible, bounded)
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let Ok(x) = w.actor_mut(a) else { return };
    let vals = [i32::from(x.status.hit_melee) + 2 + 2 * lv, i32::from(x.status.avoid_melee) + 2 + 3 * lv];
    for (&(k, f), v) in FIELDS.iter().zip(vals) {
        c.set_var(k, v);
        *f(&mut x.status) = cast_i16(v);
    }
}

/// Subtracts the stored values.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    #[test]
    fn cqb_trace() {
        traced(&mut SkillFixture::new(), 974, 3, "CQB", true);
    }

    /// hit_melee total 100, lv1 → hit_melee_skill = 104 (an earlier skill contribution of 9 is replaced, not kept
    /// beside it); the end takes the 104 back.
    #[test]
    fn cqb_assigns_the_total() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.hit_melee, a.status.avoid_melee, a.status.hit_melee_skill) = (100, 50, 9);
        }
        forced(&mut fx, 974, 1, "CQB", start, end);
        assert_eq!((st(&fx, pc).hit_melee_skill, st(&fx, pc).avoid_melee_skill), (104, 55));
        additions::remove(&mut fx.t.w, pc, "CQB");
        assert_eq!((st(&fx, pc).hit_melee_skill, st(&fx, pc).avoid_melee_skill), (0, 0));
    }
}
