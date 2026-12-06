//! H.E.ART skill 10109: Mandragora Barrier, an area defence buff scaled by the orb level.
//! Registered ids: 10109.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::heart;
use lumeris_skill::prelude::*;

use super::heart_skill_base::{buff, pcs_around};

const EP_COST: i32 = 30;

/// Needs 30 engage points and opens the orb session (`heart::try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    heart::try_cast(w, s, arg, EP_COST)
}

/// Closes the orb session, spends the EP and fires with the orb level (`heart::proc`).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    heart::proc(w, s, d, arg, lv, EP_COST, fire);
}

/// Every PC, dead ones included, in `area(caster, 550, true)` gets the buff "MandragoraBarrier" for 10000 ms with
/// `def_add_skill` and `mdef_add_skill += 150 * orb`. RNG: none.
fn fire(w: &mut World, caster: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, orbs: i32) {
    let add = 150i32.wrapping_mul(orbs);
    for t in pcs_around(w, caster, 550) {
        buff(w, t, arg, "MandragoraBarrier", add, start, end);
    }
}

fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = cast_i16(c.var("v"));
    if let Ok(x) = w.actor_mut(a) {
        x.status.def_add_skill = x.status.def_add_skill.wrapping_add(v);
        x.status.mdef_add_skill = x.status.mdef_add_skill.wrapping_add(v);
    }
}

fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = cast_i16(c.var("v"));
    if let Ok(x) = w.actor_mut(a) {
        x.status.def_add_skill = x.status.def_add_skill.wrapping_sub(v);
        x.status.mdef_add_skill = x.status.mdef_add_skill.wrapping_sub(v);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{run, st};
    use crate::group02::heart::heart_skill_base::tests::{ep, heart_fail_paths, one_orb};

    #[test]
    fn mandragora_barrier_fail_paths() {
        heart_fail_paths(10109, 30);
    }

    /// One orb: both PCs get def_add/mdef_add +150 for 10 s.
    #[tokio::test(start_paused = true)]
    async fn mandragora_barrier_one_orb_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let helper = one_orb(&mut fx, 10109, 30);
        fx.trace();
        let pc = fx.pc;
        run(&mut fx, 10109, pc, pc, 1);
        assert_eq!(ep(&fx), 0);
        assert_eq!(fx.trace().len(), 2);
        for k in [pc, helper] {
            assert_eq!((st(&fx, k).def_add_skill, st(&fx, k).mdef_add_skill), (150, 150));
        }
        fx.t.advance(10_001).await;
        assert_eq!((st(&fx, helper).def_add_skill, st(&fx, pc).mdef_add_skill), (0, 0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("10109");
    }
}
