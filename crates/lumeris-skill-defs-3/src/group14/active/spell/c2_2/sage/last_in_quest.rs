//! Last In Quest: a placement that stiffens and hits the enemies around the target on every tick.
//! Registered ids: 3315.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::ids::TaskId;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::{at, occupied, place};

const COUNTS: [i32; 6] = [0, 3, 3, 4, 4, 5];

/// Caster or target on no map, map id 0, or a non-stackable placement within 300 of `d` → -17.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let (Some((map, ..)), Some((_, x, y))) = (pos(w, s), d.and_then(|d| pos(w, d))) else {
        return -17;
    };
    if map == 0 || occupied(w, s, x, y, 300) {
        -17
    } else {
        0
    }
}

/// Places a skill actor at `d`, then runs a ticker (first tick at once, period 1000 ms) for `COUNTS[lv]` ticks of
/// factor 2.0 + 0.5 * lv. No random draws here.
// A level above 5 places nothing, so no placement is left behind.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(count_max) = at(&COUNTS, lv) else {
        return;
    };
    let Some(p) = pos(w, d) else { return };
    let Some(placement) = place(w, arg.skill.clone(), s, p) else {
        return;
    };
    let st = Quest {
        s,
        d,
        placement,
        arg: arg.partial_clone(),
        factor: 2.0f32 + 0.5f32 * f32::from(lv),
        count_max,
        count: 0,
    };
    Ticker::new("Activator", st, tick).start(w, 0, 1000);
}

struct Quest {
    s: ActorKey,
    d: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    factor: f32,
    count_max: i32,
    count: i32,
}

/// Per tick every valid attack target within 300 of `d` gets `stiff` for 1000 ms, then neutral magic at the
/// factor hits the list and SKILL goes out from the placement; after the last tick the task stops and the placement
/// is removed. Random draws: those of `magic_attack_6`, per tick.
// intentional: the area follows the target, not the placement.
fn tick(w: &mut World, st: &mut Quest, me: TaskId) -> HResult {
    if st.count >= st.count_max {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
        return Ok(());
    }
    st.arg.affected_actors.clear();
    let list = area::targets(w, st.s, st.d, 300, true);
    for &a in &list {
        let b = stiff(w, st.arg.skill.clone(), a, 1000);
        additions::apply(w, a, b);
    }
    magic_attack_6(w, st.s, &list, &mut st.arg, Element::Neutral, st.factor);
    ground::send_skill(w, st.placement, &st.arg, false);
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 at the mob: 3 ticks of Stiff 1000 + neutral magic 2.5 at 0/1000/2000 ms, deleted at 3000.
    #[tokio::test(start_paused = true)]
    async fn last_in_quest_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().repeat(3));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3315, 1, pc, mob), 0);
        let [p] = placed(&fx)[..] else {
            panic!("one placement")
        };
        fx.t.advance(0).await;
        let t = fx.trace();
        assert!(t.contains(&apply("Stiff", mob, 1000)));
        assert!(t.contains(&magic(1, Element::Neutral, 2.5)));
        fx.t.advance(2000).await;
        assert!(fx.t.w.resolve(p).is_some());
        fx.t.advance(1000).await;
        assert!(fx.t.w.resolve(p).is_none());
        assert_eq!(fx.rng_args().len(), 6);
        assert_eq!(try_cast(&mut fx, 3315, 1, pc, mob), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn last_in_quest_try_cast_occupied() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().repeat(3));
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 3315, 1, pc, mob);
        assert_eq!(try_cast(&mut fx, 3315, 1, pc, mob), -17);
    }
}
