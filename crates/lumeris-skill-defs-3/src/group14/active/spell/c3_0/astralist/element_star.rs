//! Element Star: a placement that hits the enemies around the target with all four elements on every tick.
//! Registered ids: 3432.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::{AttackResult, DefType, calc_damage_1, cause_damage};
use lumeris_map_core::combat::skill_util::{SkillList, show_vessel};
use lumeris_map_core::ids::TaskId;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{has_skill, occupied, place};

/// Per element: the factor table by level.
const TABLES: [(Element, [f32; 6]); 4] = [
    (Element::Fire, [0.0, 3.5, 0.5, 0.5, 0.5, 1.8]),
    (Element::Water, [0.0, 0.5, 3.5, 0.5, 0.5, 1.8]),
    (Element::Wind, [0.0, 0.5, 0.5, 3.5, 0.5, 1.8]),
    (Element::Earth, [0.0, 0.5, 0.5, 0.5, 3.5, 1.8]),
];

/// A non-stackable placement within 300 of `d` → -17.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    match d.and_then(|d| pos(w, d)) {
        Some((_, x, y)) if occupied(w, s, x, y, 300) => -17,
        _ => 0,
    }
}

/// Places a skill actor at `d`, then runs a ticker (first tick at once, period 4000 / 13 truncated = 307 ms) for 13
/// ticks. No random draws here.
// A level above 5 places nothing; with no factor row the ticks could never finish and the placement would stay.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if usize::from(lv) >= TABLES[0].1.len() {
        return;
    }
    let Some(p) = pos(w, d) else { return };
    let Some(placement) = place(w, arg.skill.clone(), s, p) else {
        return;
    };
    let st = Star {
        s,
        d,
        placement,
        arg: arg.partial_clone(),
        lv: usize::from(lv),
        count: 0,
    };
    Ticker::new("Activator", st, tick).start(w, 0, 307);
}

struct Star {
    s: ActorKey,
    d: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    lv: usize,
    count: i32,
}

/// Per valid attack target within 300 of `d`: the sum of four `calc_damage_1` magic hits (MDef, one per element,
/// rate 100, factor `TABLES[e][lv] + another`; `another` = 0.15 + 0.05 * L with skill 3319 at level L in
/// `skills2_2`) is dealt and shown; SKILL goes out from the placement (no affected list). After 13 ticks the task
/// stops and the placement is removed. Random draws: those of `calc_damage_1`, four per target.
fn tick(w: &mut World, st: &mut Star, me: TaskId) -> HResult {
    let another = w
        .pc(st.s)
        .ok()
        .and_then(|pc| has_skill(pc, 3319, SkillList::Skills2_2))
        .map_or(0.0, |l| 0.15f32 + f32::from(l) * 0.05f32);
    if st.count >= 13 {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
        return Ok(());
    }
    st.arg.affected_actors.clear();
    for a in area::targets(w, st.s, st.d, 300, true) {
        let mut sum = 0i32;
        for (e, t) in TABLES {
            let k = t.get(st.lv).copied().unwrap_or(0.0) + another;
            sum = sum.wrapping_add(calc_damage_1(
                w,
                false,
                st.s,
                a,
                Some(&mut st.arg),
                DefType::MDef,
                e,
                100,
                k,
                0.0,
            ));
        }
        cause_damage(w, st.s, a, sum, false);
        show_vessel(w, a, sum, 0, 0, AttackResult::Hit);
    }
    ground::send_skill(w, st.placement, &st.arg, false);
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 1 at the mob: 13 ticks every 307 ms from 0, then the placement goes.
    #[tokio::test(start_paused = true)]
    async fn element_star_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3432, 1, pc, mob), 0);
        let [p] = placed(&fx)[..] else {
            panic!("one placement")
        };
        fx.t.advance(307 * 12).await;
        assert!(fx.t.w.resolve(p).is_some());
        fx.t.advance(307).await;
        assert!(fx.t.w.resolve(p).is_none());
        assert_eq!(try_cast(&mut fx, 3432, 1, pc, mob), 0);
    }
}
