//! Element Gun: a placement that fires one bolt of each element at the target in turn.
//! Registered ids: 3409.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::flag;
use lumeris_map_core::events::SkillArgType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::spatial::distance;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::place;

/// `(factor, last tick index, period in ms)` per level.
const LEVELS: [(f32, i32, i32); 5] = [
    (3.0, 4, 1000),
    (3.8, 4, 800),
    (4.35, 4, 700),
    (4.56, 3, 500),
    (5.23, 3, 300),
];
/// The bolt of tick `count`: shown skill and element.
const BOLTS: [(u32, Element); 4] = [
    (3009, Element::Fire),
    (3017, Element::Wind),
    (3036, Element::Water),
    (3044, Element::Earth),
];
/// The flags of a killing hit: `DIE | HP_DAMAGE | ATTACK_EFFECT`.
const KILLED: u32 = flag::DIE | flag::HP_DAMAGE | flag::ATTACK_EFFECT;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor (skill 9247 lv 1, named "ElementGun") at `d`, then runs a ticker (first tick after 500 ms)
/// with the level's period. No random draws here.
// A non-PC caster places nothing, so no placement is left behind.
// A level outside 1..5 uses the defaults: factor 1, last tick index 3, period 1000 ms.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let (factor, count_max, period) = usize::from(lv)
        .checked_sub(1)
        .and_then(|i| LEVELS.get(i))
        .copied()
        .unwrap_or((1.0, 3, 1000));
    let (Some((map, ..)), Some((_, x, y))) = (pos(w, s), pos(w, d)) else {
        return;
    };
    let skill = lumeris_db::data::gd().skills.get_skill(9247, 1);
    let Some(body) = place(w, skill, s, (map, x, y)) else {
        return;
    };
    if let Ok(a) = w.actor_mut(body) {
        a.name = "ElementGun".into();
    }
    let st = Gun {
        s,
        d,
        body,
        bolt: SkillArg::default(),
        factor,
        count_max,
        count: 0,
    };
    Ticker::new("ActivatorA", st, tick).start(w, 500, period);
}

struct Gun {
    s: ActorKey,
    d: ActorKey,
    body: ActorKey,
    bolt: SkillArg,
    factor: f32,
    count_max: i32,
    count: i32,
}

/// Ticks while `count <= count_max`. With the target within 600 of the placement, bolt `count` (Fire, Wind, Water,
/// Earth: skill 3009/3017/3036/3044 lv 1) hits by `magic_attack_1` at the factor, sent from the placement
/// (x = y = 255) as SKILL to everyone; a killing hit ends it. Random draws: those of `magic_attack_1`, per bolt.
// intentional: lv 1-3 have a 5th tick (count 4) that sends the 4th bolt again without an attack; the shared arg keeps
// its old flags.
fn tick(w: &mut World, st: &mut Gun, me: TaskId) -> HResult {
    if st.count > st.count_max {
        ground::remove(w, st.body);
        w.deactivate_task(me);
        return Ok(());
    }
    // a target that left the world counts as out of range
    if w.resolve(st.d).is_some() && distance(w, st.body, st.d) <= 600 {
        let bolt = usize::try_from(st.count)
            .ok()
            .and_then(|i| BOLTS.get(i))
            .copied();
        if let Some((id, _)) = bolt {
            st.bolt.skill = lumeris_db::data::gd().skills.get_skill(id, 1);
        }
        st.bolt.arg_type = SkillArgType::Active;
        st.bolt.s_actor = w.resolve(st.body).map_or(0, |a| a.actor.actor_id.0);
        st.bolt.d_actor = w.resolve(st.d).map_or(0, |a| a.actor.actor_id.0);
        (st.bolt.x, st.bolt.y) = (255, 255);
        if let Some((_, e)) = bolt {
            magic_attack_1(w, st.s, st.d, &mut st.bolt, e, st.factor);
        }
        ground::send_skill(w, st.body, &st.bolt, true);
        if st.bolt.flag.contains(&KILLED) {
            ground::remove(w, st.body);
            w.deactivate_task(me);
        }
    }
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 1 at the mob: bolts Fire, Wind, Water, Earth (3.0) at 500/1500/2500/3500 ms, a stale 5th tick at 4500,
    /// the placement deleted at 5500.
    #[tokio::test(start_paused = true)]
    async fn element_gun_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().repeat(4));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3409, 1, pc, mob), 0);
        let [p] = placed(&fx)[..] else {
            panic!("one placement")
        };
        assert_eq!(
            fx.trace(),
            [Tr::Task {
                name: "ActivatorA".into(),
                due: 500
            }]
        );
        fx.t.advance(500).await;
        assert!(fx.trace().contains(&magic(1, Element::Fire, 3.0)));
        fx.t.advance(3000).await;
        let t = fx.trace();
        for e in [Element::Wind, Element::Water, Element::Earth] {
            assert!(t.contains(&magic(1, e, 3.0)));
        }
        fx.t.advance(1000).await;
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Magic { .. })));
        assert!(fx.t.w.resolve(p).is_some());
        fx.t.advance(1000).await;
        assert!(fx.t.w.resolve(p).is_none());
        assert_eq!(fx.rng_args().len(), 8);
    }

    /// A non-PC caster places nothing.
    #[test]
    fn element_gun_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        let (p, mob) = (fx.partner, fx.mob);
        run(&mut fx, 3409, 1, p, mob);
        assert!(placed(&fx).is_empty());
    }
}
