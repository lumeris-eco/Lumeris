//! Explorer skill 2171: barbed trap, a repeating trap that hits and slows.
//! Registered ids: 2171.

use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::trap::{self, PosType, TrapDef};
use lumeris_skill::prelude::*;

const FACTORS: [f32; 6] = [0.0, 0.9, 1.15, 1.2, 1.35, 1.55];

/// Takes a trap item if there is one; always 0 (`trap::try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    trap::try_cast(w, s)
}

/// Places a repeating trap, range 100, on the caster's cell, lifetime `22000-2000*lv`. RNG: none at placement.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let def =
        TrapDef { one_times: false, range: 100, pos: PosType::SActor, lifetime: 22000 - 2000 * i32::from(lv), proc_skill };
    trap::proc(w, s, arg, lv, &def);
}

/// `physical_attack_1(m, FACTORS[lv])`; if `m` lacks "SlowFoot": a SlowFoot resist roll at rate `30+10*lv` →
/// `move_speed_down(11000-1000*lv)`. RNG: [`physical_attack_1` draws] → the resist roll `rnd(0, 99)`.
// intentional: the check reads "SlowFoot", never the "MoveSpeedDown" applied below, so the slow can be rolled again
fn proc_skill(w: &mut World, s: ActorKey, m: ActorKey, _trap: ActorKey, arg: &mut SkillArg, lv: u8, _factor: f32) {
    // a level above 5 has no factor entry: nothing happens
    let Some(&factor) = FACTORS.get(usize::from(lv)) else { return };
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, m, arg, element, factor);
    if additions::has(w, m, "SlowFoot") {
        return;
    }
    // resist roll
    if can_addition_apply_default(w, s, m, DefaultAdditions::SlowFoot, 30 + 10 * i32::from(lv)) {
        let b = move_speed_down(w, arg.skill.clone(), m, 11000 - 1000 * i32::from(lv));
        additions::apply(w, m, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::trap;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: a physical attack k 0.9 then rate 40, draw 39 → MoveSpeedDown(10000); the trap stays and fires again on
    /// the next move (the "SlowFoot" check never sees MoveSpeedDown): another attack and another roll.
    #[tokio::test(start_paused = true)]
    async fn barbed_trap_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain([39]).chain(PHYS).chain([98]));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2171, pc, mob, 1).0, 0);
        let [t] = placed(&fx)[..] else { panic!("one trap") };
        fx.trace();
        fx.t.step(|w| trap::on_actor_move(w, t, mob));
        assert_eq!(fx.trace(), [phys(0.9), apply("MoveSpeedDown", mob, 10000)]);
        fx.t.step(|w| trap::on_actor_move(w, t, mob));
        assert_eq!(fx.trace(), [phys(0.9)]);
        assert_eq!(fx.rng_args().len(), 2 * PHYS.len() + 2);
        assert_eq!(placed(&fx), [t]);
        fx.check_clean("2171 lv1");
    }
}
