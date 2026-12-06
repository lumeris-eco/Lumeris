//! Star Love: one delayed hit around the target.
//! Registered ids: 7169.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::calc_damage::calc_damage;
use lumeris_map_core::combat::damage::{AttackResult, CalcOpts, DefType, fix_attack_1};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, show_vessel};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a ground skill actor on `d`'s map with `HandlerKind::Null`, not stackable, then starts the ticker (due
/// 650 ms, period 500 ms). RNG: none.
// intentional (client-visible): the placement's coordinates are never set, so it sits at (0,0)
// a target that is gone aborts the cast before the placement
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(map_id) = w.resolve(d).map(|a| a.actor.map_id) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, 0, 0, HandlerKind::Null, 0) else { return };
    Ticker::new("StarLove", Love { s, d, actor, arg: arg.partial_clone(), count: 0 }, tick).start(w, 650, 500);
}

const FACTOR: f32 = 24.0;
const COUNT_MAX: i32 = 1;

struct Love {
    s: ActorKey,
    d: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    count: i32,
}

/// The first tick hits every valid target within 200 of `d` (included) with `fix_attack_1` of the physical plus the
/// magic `calc_damage` at 24.0 (both `DefType::Def`) and shows its vessel; the next tick stops and deletes the
/// placement.
/// RNG: per target [`calc_damage` physical draws], [`calc_damage` magic draws], [`fix_attack_1` draws, fixed attack].
// intentional: the magic part uses `DefType::Def`, not `DefType::MDef`
fn tick(w: &mut World, st: &mut Love, me: TaskId) -> HResult {
    if st.count >= COUNT_MAX {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    let o = CalcOpts { def_type: DefType::Def, element: Element::Neutral, ele_value: 0, atk_bonus: FACTOR, skill_cri_bonus: 0, cri_damage_bonus: 0, ignore: 0.0 };
    for i in area::area(w, st.d, 200, true) {
        if !check_valid_attack_target(w, st.s, i) {
            continue;
        }
        let (d1, _) = calc_damage(w, true, st.s, i, Some(&mut st.arg), &o);
        let (d2, _) = calc_damage(w, false, st.s, i, Some(&mut st.arg), &o);
        let total = d1.wrapping_add(d2);
        fix_attack_1(w, st.s, i, &mut st.arg, Element::Neutral, total as f32);
        show_vessel(w, i, total, 0, 0, AttackResult::Hit);
    }
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// On the mob: tick 1 (650 ms) hits the mob once, tick 2 (1150 ms) deletes the placement at (0,0).
    #[tokio::test(start_paused = true)]
    async fn star_love_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 7169).expect("7169 registered");
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(e, pc, mob, 1), 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "StarLove".into(), due: 650 }]);
        let placed = fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.actors_by_id.len());
        assert_eq!(placed, Some(4));
        fx.script(TICK);
        fx.t.advance(650).await;
        assert_eq!(fx.rng_args(), TICK_ARGS);
        let tr = fx.trace();
        assert_eq!(tr.iter().filter(|t| matches!(t, Tr::Fix { .. })).count(), 1, "{tr:?}");
        fx.t.advance(500).await;
        assert_eq!(fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.actors_by_id.len()), Some(3));
        fx.check_clean("7169");
    }

    // physical `calc_damage`: crit miss, hit, no avoid, no guard, 0; magic the same; `fix_attack_1` wear roll
    const TICK: [i32; 11] = [100, 1, 100, 100, 0, 100, 1, 100, 100, 0, 6000];
    const TICK_ARGS: [(i32, i32); 11] = [(1, 100), (1, 100), (1, 100), (1, 100), (0, 0), (1, 100), (1, 100), (1, 100), (1, 100), (0, 0), (0, 6000)];

    /// A target that is gone aborts the cast: nothing is placed.
    #[test]
    fn star_love_missing_target_aborts() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        lumeris_map_core::world::actors::delete_actor(fx.w(), mob);
        lumeris_map_core::world::actors::drop_actor(fx.w(), mob);
        let e = ROWS.iter().find(|e| e.id == 7169).expect("7169 registered");
        assert_eq!(fx.cast(e, fx.pc, mob, 1), 0);
        assert!(fx.trace().is_empty());
    }
}
