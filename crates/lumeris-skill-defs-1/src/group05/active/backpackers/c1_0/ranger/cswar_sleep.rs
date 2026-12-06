//! Ranger skill 2197 (mob variants 9000, 9001): a repeating stiffen-and-push trap.
//! Registered ids: 2197, 9000, 9001.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, push_back};
use lumeris_skill::kit::trap::{self, PosType, TrapDef};
use lumeris_skill::prelude::*;

const RANGES: [u32; 6] = [0, 100, 200, 200, 300, 300];
const LIFETIMES: [i32; 6] = [0, 3000, 4000, 5000, 5000, 6000];
const PUSH: [i32; 6] = [0, 3, 4, 4, 5, 5];

/// Takes one trap item when the caster has one; always returns 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    trap::try_cast(w, s)
}

/// Places a repeating trap on the caster, range `RANGES[lv]`, lifetime `2000 + 1000 * lv` ms (cast level even for
/// the mob variants). RNG: none at placement.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    // a level above 5 places no trap
    let Some(&range) = RANGES.get(usize::from(lv)) else { return };
    let proc_skill: trap::ProcSkillFn = if mob_use { proc_skill_mob } else { proc_skill };
    let def = TrapDef { one_times: false, range, pos: PosType::SActor, lifetime: 2000 + 1000 * i32::from(lv), proc_skill };
    trap::proc(w, s, arg, lv, &def);
}

/// Mob variants (ids 9000, 9001): the trigger runs at level 5.
fn proc_skill_mob(w: &mut World, s: ActorKey, m: ActorKey, t: ActorKey, arg: &mut SkillArg, _lv: u8, f: f32) {
    proc_skill(w, s, m, t, arg, 5, f);
}

/// When `m` lacks "Stiff": `can_addition_apply_default(Stiff, 100)` → `stiff(LIFETIMES[lv])` and
/// `push_back(s, m, PUSH[lv])` (away from the caster).
/// RNG: one `rnd(0, 99)` in `can_addition_apply_default` → [`push_back` draws].
fn proc_skill(w: &mut World, s: ActorKey, m: ActorKey, _trap: ActorKey, arg: &mut SkillArg, lv: u8, _factor: f32) {
    let (Some(&life), Some(&push)) = (LIFETIMES.get(usize::from(lv)), PUSH.get(usize::from(lv))) else { return };
    if additions::has(w, m, "Stiff") {
        return;
    }
    if can_addition_apply_default(w, s, m, DefaultAdditions::Stiff, 100) {
        let b = stiff(w, arg.skill.clone(), m, life);
        additions::apply(w, m, b);
        push_back(w, s, m, push);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::trap;
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: range 100, lifetime 3000; the mob steps on it: rate 100, draw 98 applies Stiff(3000) and pushes 3 cells;
    /// the trap stays (not one-time); a second move finds Stiff and draws nothing.
    #[tokio::test(start_paused = true)]
    async fn cswar_sleep_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([98]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2197, pc, mob, 1).0, 0);
        let [t] = placed(&fx)[..] else { panic!("one trap") };
        assert_eq!(fx.t.w.actor(t).map(|a| a.sight_range).ok(), Some(100));
        fx.trace();
        fx.t.step(|w| trap::on_actor_move(w, t, mob));
        assert_eq!(fx.rng_args(), [(0, 99)]);
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&apply("Stiff", mob, 3000)));
        assert!(tr.contains(&Tr::PushBack { n: 3 }), "{tr:?}");
        assert_eq!(placed(&fx), [t]);
        fx.t.step(|w| trap::on_actor_move(w, t, mob));
        assert_eq!(fx.rng_args().len(), 1);
        fx.check_clean("2197 lv1");
    }

    /// 9000 (mob variant): the trigger uses lv 5 (Stiff 6000) while the range keeps the cast level 1.
    #[tokio::test(start_paused = true)]
    async fn cswar_sleep_mob_use_forces_lv5() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc(&mut fx, 9000, pc, mob, 1);
        let [t] = placed(&fx)[..] else { panic!("one trap") };
        assert_eq!(fx.t.w.actor(t).map(|a| a.sight_range).ok(), Some(100));
        fx.trace();
        fx.t.step(|w| trap::on_actor_move(w, t, mob));
        assert_eq!(fx.trace().first(), Some(&apply("Stiff", mob, 6000)));
    }

    /// A level above 5 places no trap.
    #[test]
    fn cswar_sleep_lv6_places_nothing() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2197, pc, mob, 6);
        assert!(placed(&fx).is_empty());
    }
}
