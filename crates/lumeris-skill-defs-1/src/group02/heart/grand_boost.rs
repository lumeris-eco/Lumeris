//! H.E.ART skill 10101: Grand Boost, an area cast-speed buff scaled by the orb level.
//! Registered ids: 10101.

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

/// Every PC, dead ones included, in `area(caster, 550, true)` gets the buff "GrandBoost" for 10000 ms with
/// `cspd_skill += 50 * orb`. RNG: none.
fn fire(w: &mut World, caster: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, orbs: i32) {
    let add = 50i32.wrapping_mul(orbs);
    for t in pcs_around(w, caster, 550) {
        buff(w, t, arg, "GrandBoost", add, start, end);
    }
}

fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.cspd_skill = x.status.cspd_skill.wrapping_add(cast_i16(c.var("v")));
    }
}

fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.cspd_skill = x.status.cspd_skill.wrapping_sub(cast_i16(c.var("v")));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{run, st};
    use crate::group02::heart::heart_skill_base::tests::{ep, heart_fail_paths, one_orb};
    use lumeris_skill::prelude::*;

    #[test]
    fn grand_boost_fail_paths() {
        heart_fail_paths(10101, 30);
    }

    /// One orb: EP 30 spent; both PCs get GrandBoost (cspd +50), the mob and the partner do not.
    #[tokio::test(start_paused = true)]
    async fn grand_boost_one_orb_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let helper = one_orb(&mut fx, 10101, 30);
        fx.trace();
        let pc = fx.pc;
        run(&mut fx, 10101, pc, pc, 1);
        assert_eq!(ep(&fx), 0);
        assert_eq!(
            fx.trace(),
            [
                Tr::Apply { name: "GrandBoost".into(), target: pc, life: 10000 },
                Tr::Apply { name: "GrandBoost".into(), target: helper, life: 10000 },
            ]
        );
        assert_eq!((st(&fx, pc).cspd_skill, st(&fx, helper).cspd_skill), (50, 50));
        fx.t.advance(10_001).await;
        assert_eq!((st(&fx, pc).cspd_skill, st(&fx, helper).cspd_skill), (0, 0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("10101");
    }
}
