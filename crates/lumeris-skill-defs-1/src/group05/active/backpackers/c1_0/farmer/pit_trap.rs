//! Farmer skill 2170: a one-time slowing trap.
//! Registered ids: 2170.

use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::trap::{self, PosType, TrapDef};
use lumeris_skill::prelude::*;

const LIFETIMES: [i32; 6] = [0, 6000, 5500, 5000, 4500, 4000];

/// Takes one trap item when the caster has one; always returns 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    trap::try_cast(w, s)
}

/// Places a one-time trap of range 100 on the caster, lifetime `22000 - 2000 * lv` ms. RNG: none at placement.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let def =
        TrapDef { one_times: true, range: 100, pos: PosType::SActor, lifetime: 22000 - 2000 * i32::from(lv), proc_skill };
    trap::proc(w, s, arg, lv, &def);
}

/// `can_addition_apply_default(SlowFoot, 30 + 10 * lv)` → `move_speed_down(LIFETIMES[lv])`.
/// RNG: one `rnd(0, 99)` in `can_addition_apply_default`.
fn proc_skill(w: &mut World, s: ActorKey, m: ActorKey, _trap: ActorKey, arg: &mut SkillArg, lv: u8, _factor: f32) {
    let rate = 30 + 10 * i32::from(lv);
    if can_addition_apply_default(w, s, m, DefaultAdditions::SlowFoot, rate) {
        // a level above 5 applies no addition
        let Some(&life) = LIFETIMES.get(usize::from(lv)) else { return };
        let b = move_speed_down(w, arg.skill.clone(), m, life);
        additions::apply(w, m, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::trap;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: rate 40; draw 39 applies MoveSpeedDown(6000) on the mob, trap gone.
    #[tokio::test(start_paused = true)]
    async fn pit_trap_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([39]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2170, pc, mob, 1).0, 0);
        let [t] = placed(&fx)[..] else { panic!("one trap") };
        fx.trace();
        fx.t.step(|w| trap::on_actor_move(w, t, mob));
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [apply("MoveSpeedDown", mob, 6000)]);
        assert!(placed(&fx).is_empty());
        fx.check_clean("2170 lv1");
    }

    /// Draw 40 misses: no addition, the one-time trap is spent anyway.
    #[tokio::test(start_paused = true)]
    async fn pit_trap_roll_fails() {
        let mut fx = SkillFixture::new();
        fx.script([40]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2170, pc, mob, 1);
        let [t] = placed(&fx)[..] else { panic!("one trap") };
        fx.trace();
        fx.t.step(|w| trap::on_actor_move(w, t, mob));
        fx.rng_args();
        assert!(fx.trace().is_empty());
        assert!(placed(&fx).is_empty());
    }
}
