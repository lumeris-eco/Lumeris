//! Alchemist skill 2390: tosses a chemical that leaves a status-inflicting area on the ground.
//! Registered ids: 2390.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, count_item, take_item};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

const ITEMS: [u32; 6] = [0, 10000308, 10000303, 10000302, 10000300, 10000307];
const PERIODS: [i32; 6] = [0, 15000, 15000, 20000, 20000, 18000];

/// Whether a placed skill already sits within 150 of the cast cell on the caster's map (`check_actor_skill_in_range`).
fn occupied(w: &World, s: ActorKey, arg: &SkillArg) -> bool {
    let (Some((x, y)), Some(map_id)) = (area::ground(w, s, arg), w.resolve(s).map(|a| a.actor.map_id)) else { return true };
    check_actor_skill_in_range(w, map_id, x, y, 150)
}

/// A placement within 150 of the cast cell → -17; else the chemical item of the skill level is taken → 0, missing →
/// -2; a level outside 1..5 → -17.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    if occupied(w, s, arg) {
        return -17;
    }
    let lv = arg.skill.as_ref().map_or(0, |k| k.level);
    let Some(&item) = ITEMS.get(usize::from(lv)).filter(|_| lv >= 1) else { return -17 };
    if count_item(w, s, item) > 0 {
        take_item(w, s, item, 1);
        return 0;
    }
    -2
}

/// Re-checks the range (occupied → nothing), places a skill actor at the cast cell and starts its ticker: first tick
/// after 1000 ms, period `PERIODS[lv]`, lifetime 20000, rate `40-5*lv`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if occupied(w, s, arg) {
        return;
    }
    // A level above 5 or a missing skill places nothing.
    // security: lv 0 has period 0, which would tick every scheduler pass and never expire; nothing is placed
    let (Some(&period), Some(skill)) = (PERIODS.get(usize::from(lv)).filter(|&&p| p > 0), arg.skill.clone()) else {
        return;
    };
    let (Some((x, y)), Some(map_id)) = (area::ground(w, s, arg), w.resolve(d).map(|a| a.actor.map_id)) else { return };
    let Some(placement) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Chemical { s, placement, arg: arg.partial_clone(), lifetime: 20000, period, rate: 40 - 5 * i32::from(lv) };
    Ticker::new("Activator", st, tick).start(w, 1000, period);
}

/// Builds a status addition (`concrete::move_speed_down(w, skill, act, life)`, …).
type Make = fn(&mut World, Option<lumeris_db::skill::Skill>, ActorKey, i32) -> additions::Buff;

struct Chemical {
    s: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    lifetime: i32,
    period: i32,
    rate: i32,
}

/// While lifetime is left (`-= period`), every valid target within 150 of the placement (`area::targets`) gets a
/// resist roll for the status of the skill level: 1 SlowFoot → MoveSpeedDown, 2 Silence, 3 Poison, 4 Confuse,
/// 5 Stun, each 10000 ms; no damage, no SKILL packet. Once the lifetime is spent the task stops and the placement is
/// removed. RNG: per target one resist roll `rnd(0, 99)`.
fn tick(w: &mut World, st: &mut Chemical, me: TaskId) -> HResult {
    if st.lifetime <= 0 {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
        return Ok(());
    }
    st.lifetime -= st.period;
    let skill = st.arg.skill.clone();
    let lv = skill.as_ref().map_or(0, |k| k.level);
    for act in area::targets(w, st.s, st.placement, 150, false) {
        let (which, make): (_, Make) = match lv {
            1 => (DefaultAdditions::SlowFoot, concrete::move_speed_down),
            2 => (DefaultAdditions::Silence, concrete::silence),
            3 => (DefaultAdditions::Poison, concrete::poison),
            4 => (DefaultAdditions::Confuse, concrete::confuse),
            5 => (DefaultAdditions::Stun, concrete::stun),
            _ => continue,
        };
        // resist roll
        if can_addition_apply_default(w, st.s, act, which, st.rate) {
            let b = make(w, skill.clone(), act, 10000);
            additions::apply(w, act, b);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    fn place(fx: &mut SkillFixture, lv: u8) {
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(fx, 2390, lv, pc, mob);
        (a.x, a.y) = PC_CELL;
        let e = entry(2390);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut a, lv));
    }

    /// lv 1 at the PC's cell: rolls at 1 s and 16 s (period 15000, lifetime 20000), rate 35; draw 34 applies
    /// MoveSpeedDown(10000) on the mob, draw 35 does not; deleted at 31 s.
    #[tokio::test(start_paused = true)]
    async fn throw_chemical_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([34, 35]);
        place(&mut fx, 1);
        let [p] = placed(&fx)[..] else { panic!("one placement") };
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 1000 }]);
        fx.t.advance(1000).await;
        let mob = fx.mob;
        assert_eq!(fx.trace(), [Tr::Area { center: PC_POS, r: 150, n: 3 }, apply("MoveSpeedDown", mob, 10000)]);
        fx.t.advance(15000).await;
        assert_eq!(fx.trace(), [Tr::Area { center: PC_POS, r: 150, n: 3 }]);
        assert_eq!(fx.rng_args(), [(0, 99), (0, 99)]);
        fx.t.advance(15000).await;
        assert!(fx.t.w.resolve(p).is_none());
        fx.check_clean("2390 lv1");
    }

    /// A second cast next to a live placement: `try_cast` -17 and `proc` places nothing.
    #[tokio::test(start_paused = true)]
    async fn throw_chemical_occupied() {
        let mut fx = SkillFixture::new();
        place(&mut fx, 1);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(&fx, 2390, 1, pc, mob);
        (a.x, a.y) = PC_CELL;
        let e = entry(2390);
        assert_eq!(fx.t.step(|w| (e.try_cast)(w, pc, Some(mob), &mut a)), -17);
        place(&mut fx, 1);
        assert_eq!(placed(&fx).len(), 1);
    }

    /// security: lv 0 (period 0) places nothing.
    #[test]
    fn throw_chemical_lv0_places_nothing() {
        let mut fx = SkillFixture::new();
        place(&mut fx, 0);
        assert!(placed(&fx).is_empty());
    }

    /// Free cell, no chemical in the bag: -2.
    #[test]
    fn throw_chemical_try_cast_needs_item() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(&fx, 2390, 1, pc, mob);
        (a.x, a.y) = PC_CELL;
        let e = entry(2390);
        assert_eq!(fx.t.step(|w| (e.try_cast)(w, pc, Some(mob), &mut a)), -2);
    }
}
