//! Avoid Up (Assassin passive): raises melee and ranged avoid by a share of the current values.
//! Registered ids: 977.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const MELEE: [f32; 4] = [0.0, 0.05, 0.07, 0.11];
const RANGED: [f32; 4] = [0.0, 0.06, 0.08, 0.10];
const FIELDS: [(&str, Field); 2] =
    [("AvoidUp_avoid_melee", |s| &mut s.avoid_melee_skill), ("AvoidUp_avoid_ranged", |s| &mut s.avoid_ranged_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "AvoidUp" on the caster. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "AvoidUp", true, start, end);
}

/// `(avoid_melee as f32 * MELEE[lv]) as i32` and the same for ranged, added to the `_skill` fields.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(level(c));
    // a level past the table ends the handler here and adds nothing
    let (Some(&m), Some(&r)) = (MELEE.get(lv), RANGED.get(lv)) else { return };
    let Ok((am, ar)) = w.actor(a).map(|x| (x.status.avoid_melee, x.status.avoid_ranged)) else { return };
    let (vm, vr) = (cast_i32_f32(f32::from(am) * m), cast_i32_f32(f32::from(ar) * r));
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, vm), (FIELDS[1].0, FIELDS[1].1, vr)]);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    /// Expected values, avoid 100/200/300: melee lv1 5/10/15, lv2 7/14/21, lv3 11/22/33; ranged lv1 6/12/18, lv2
    /// 8/16/24, lv3 10/20/30.
    #[test]
    fn avoid_up_trace() {
        traced(&mut SkillFixture::new(), 977, 1, "AvoidUp", true);
        let want = [[(5, 6), (10, 12), (15, 18)], [(7, 8), (14, 16), (21, 24)], [(11, 10), (22, 20), (33, 30)]];
        for (lv, row) in (1u8..=3).zip(want) {
            for (avoid, (m, r)) in [100u16, 200, 300].into_iter().zip(row) {
                let mut fx = SkillFixture::new();
                let pc = fx.pc;
                if let Ok(a) = fx.t.w.actor_mut(pc) {
                    (a.status.avoid_melee, a.status.avoid_ranged) = (avoid, avoid);
                }
                forced(&mut fx, 977, lv, "AvoidUp", start, end);
                let s = st(&fx, pc);
                assert_eq!((s.avoid_melee_skill, s.avoid_ranged_skill), (m, r), "lv {lv} avoid {avoid}");
                additions::remove(&mut fx.t.w, pc, "AvoidUp");
                assert_eq!((st(&fx, pc).avoid_melee_skill, st(&fx, pc).avoid_ranged_skill), (0, 0));
            }
        }
    }
}
