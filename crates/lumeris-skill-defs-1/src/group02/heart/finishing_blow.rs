//! H.E.ART skill 10103: Finishing Blow, a self attack buff scaled by the orb level.
//! Registered ids: 10103.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::heart;
use lumeris_skill::prelude::*;

use super::heart_skill_base::buff;

const EP_COST: i32 = 20;

/// Needs 20 engage points and opens the orb session (`heart::try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    heart::try_cast(w, s, arg, EP_COST)
}

/// Closes the orb session, spends the EP and fires with the orb level (`heart::proc`).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    heart::proc(w, s, d, arg, lv, EP_COST, fire);
}

/// Self buff "FinishingBlow" for 10000 ms: `min_atk1_skill += 300 * orb`, `max_atk1_skill += 300 * orb`. RNG: none.
fn fire(w: &mut World, caster: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, orbs: i32) {
    buff(w, caster, arg, "FinishingBlow", 300i32.wrapping_mul(orbs), start, end);
}

fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = cast_i16(c.var("v"));
    if let Ok(x) = w.actor_mut(a) {
        x.status.min_atk1_skill = x.status.min_atk1_skill.wrapping_add(v);
        x.status.max_atk1_skill = x.status.max_atk1_skill.wrapping_add(v);
    }
}

fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = cast_i16(c.var("v"));
    if let Ok(x) = w.actor_mut(a) {
        x.status.min_atk1_skill = x.status.min_atk1_skill.wrapping_sub(v);
        x.status.max_atk1_skill = x.status.max_atk1_skill.wrapping_sub(v);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{run, st};
    use crate::group02::heart::heart_skill_base::tests::{ep, heart_fail_paths, one_orb};

    #[test]
    fn finishing_blow_fail_paths() {
        heart_fail_paths(10103, 20);
    }

    /// One orb: EP 20 spent, self buff atk1 min/max +300 for 10 s.
    #[tokio::test(start_paused = true)]
    async fn finishing_blow_one_orb_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        one_orb(&mut fx, 10103, 20);
        fx.trace();
        let pc = fx.pc;
        run(&mut fx, 10103, pc, pc, 1);
        assert_eq!(ep(&fx), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "FinishingBlow".into(), target: pc, life: 10000 }]);
        assert_eq!((st(&fx, pc).min_atk1_skill, st(&fx, pc).max_atk1_skill), (300, 300));
        fx.t.advance(10_001).await;
        assert_eq!((st(&fx, pc).min_atk1_skill, st(&fx, pc).max_atk1_skill), (0, 0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("10103");
    }
}
