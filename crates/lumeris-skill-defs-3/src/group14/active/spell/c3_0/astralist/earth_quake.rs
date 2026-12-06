//! Earth Quake: a placement that stiffens and hits the enemies around it with earth magic on every tick.
//! Registered ids: 3398.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::SkillList;
use lumeris_map_core::ids::TaskId;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{at, has_skill, occupied, place};

const COUNTS: [i32; 6] = [0, 5, 5, 6, 6, 7];
const BONUS_3049: [f32; 6] = [0.0, 0.0, 0.3, 0.5, 0.7, 0.9];
/// Tick count by the caster's level of skill 3025 (row, from lv 1) and this skill's level (column, from lv 1).
const COUNTS_3025: [[i32; 5]; 5] = [
    [5, 6, 6, 7, 7],
    [6, 6, 7, 7, 8],
    [7, 7, 8, 8, 9],
    [7, 8, 8, 9, 10],
    [8, 9, 10, 11, 12],
];

/// A non-stackable placement within 300 of the cast cell → -17.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    match area::ground(w, s, arg) {
        Some((x, y)) if !occupied(w, s, x, y, 300) => 0,
        _ => -17,
    }
}

/// Places a skill actor on the caster's map at `d`, then runs a ticker (first tick at once, period 400 ms); factor
/// 0.95 + 0.05 * lv (plus `BONUS_3049[lv]` when the caster has 3049), tick count `COUNTS[lv]` or, with 3025, from
/// `COUNTS_3025`. No random draws here.
// intentional: the 3049 bonus is looked up by this skill's level, not by the level of 3049.
// A level above 5 places nothing, so no placement is left behind.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(mut count_max), Some(bonus)) = (at(&COUNTS, lv), at(&BONUS_3049, lv)) else {
        return;
    };
    let mut factor = 0.95f32 + f32::from(lv) * 0.05f32;
    if let Ok(pc) = w.pc(s) {
        if has_skill(pc, 3049, SkillList::Skills2_1).is_some() {
            factor += bonus;
        }
        if let Some(t) = has_skill(pc, 3025, SkillList::Skills2_1)
            && let Some(row) = usize::from(t)
                .checked_sub(1)
                .and_then(|i| COUNTS_3025.get(i))
            && let Some(c) = usize::from(lv).checked_sub(1).and_then(|i| row.get(i))
        {
            count_max = *c;
        }
    }
    let (Some((map, ..)), Some((_, x, y))) = (pos(w, s), pos(w, d)) else {
        return;
    };
    let Some(placement) = place(w, arg.skill.clone(), s, (map, x, y)) else {
        return;
    };
    let st = Quake {
        s,
        placement,
        arg: arg.partial_clone(),
        factor,
        count_max,
        count: 0,
    };
    Ticker::new("Activator", st, tick).start(w, 0, 400);
}

struct Quake {
    s: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    factor: f32,
    count_max: i32,
    count: i32,
}

/// Per tick every valid attack target within 300 of the placement gets `stiff` for 100 ms, then earth magic at the
/// factor hits the list and SKILL goes out from the placement; after the last tick the task stops and the placement
/// is removed. Random draws: those of `magic_attack_6`, per tick.
fn tick(w: &mut World, st: &mut Quake, me: TaskId) -> HResult {
    if st.count >= st.count_max {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
        return Ok(());
    }
    st.arg.affected_actors.clear();
    let list = area::targets(w, st.s, st.placement, 300, false);
    for &a in &list {
        let b = stiff(w, st.arg.skill.clone(), a, 100);
        additions::apply(w, a, b);
    }
    magic_attack_6(w, st.s, &list, &mut st.arg, Element::Earth, st.factor);
    ground::send_skill(w, st.placement, &st.arg, false);
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 1 at the mob: 5 ticks of Stiff 100 + earth magic 1.0 every 400 ms, deleted on the 6th.
    #[tokio::test(start_paused = true)]
    async fn earth_quake_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().repeat(5));
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(&fx, 3398, 1, pc, mob);
        (a.x, a.y) = MOB_CELL;
        assert_eq!(cast_arg(&mut fx, 3398, 1, pc, mob, a), 0);
        let [p] = placed(&fx)[..] else {
            panic!("one placement")
        };
        fx.t.advance(0).await;
        let t = fx.trace();
        assert!(t.contains(&apply("Stiff", mob, 100)));
        assert!(t.contains(&magic(1, Element::Earth, 1.0)));
        fx.t.advance(1600).await;
        assert!(fx.t.w.resolve(p).is_some());
        fx.t.advance(400).await;
        assert!(fx.t.w.resolve(p).is_none());
        assert_eq!(fx.rng_args().len(), 10);
    }

    #[test]
    fn earth_quake_try_cast_occupied() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(&fx, 3398, 1, pc, mob);
        (a.x, a.y) = MOB_CELL;
        cast_arg(&mut fx, 3398, 1, pc, mob, a.clone());
        assert_eq!(cast_arg(&mut fx, 3398, 1, pc, mob, a), -17);
    }

    /// The 3049 bonus is looked up by this skill's level: 3049 lv 1 + Earth Quake lv 3 → 0.95+0.15+0.5; with 3025
    /// lv 2 the count comes from row 2 (lv 3 → 7 ticks).
    #[tokio::test(start_paused = true)]
    async fn earth_quake_3049_bonus_uses_own_level() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().repeat(7));
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2_1.insert(3049, sk(3049, 1));
            p.skills2_1.insert(3025, sk(3025, 2));
        }
        let mut a = arg(&fx, 3398, 3, pc, mob);
        (a.x, a.y) = MOB_CELL;
        assert_eq!(cast_arg(&mut fx, 3398, 3, pc, mob, a), 0);
        fx.t.advance(0).await;
        assert!(fx.trace().contains(&magic(1, Element::Earth, 0.95f32 + 3.0 * 0.05f32 + 0.5f32)));
        fx.t.advance(400 * 7).await;
        assert_eq!(fx.rng_args().len(), 14);
        assert!(placed(&fx).is_empty());
    }
}
