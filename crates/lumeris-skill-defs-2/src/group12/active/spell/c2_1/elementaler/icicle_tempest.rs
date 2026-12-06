//! Elementaler skill 3264: Icicle Tempest, a placed water storm that stiffens and hits the targets around it.
//! Registered ids: 3264.
//!
//! Also holds the placed-storm ticker shared with Lava Flow.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use super::super::druid::flash_light::blocked;

pub(crate) struct Storm {
    pub caster: ActorKey,
    pub actor: ActorKey,
    pub arg: SkillArg,
    pub count: i32,
    pub count_max: i32,
    pub factor: f32,
    pub element: Element,
}

/// Places the storm skill actor at the cast cell on the caster's map and starts its ticker (due 0).
pub(crate) fn place(w: &mut World, s: ActorKey, arg: &SkillArg, name: &'static str, period: i32, mut st: Storm) {
    let (Some(map_id), Some((x, y))) = (w.resolve(s).map(|a| a.actor.map_id), area::ground(w, s, arg)) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    st.actor = actor;
    Ticker::new(name, st, tick).start(w, 0, period);
}

/// While `count < count_max` the valid targets within 300 of the storm are stiffened 400 ms and take
/// `magic_attack_6(element, factor)`, then SKILL from the storm, not to itself; after that the storm is removed.
/// RNG: per tick [magic attack draws].
fn tick(w: &mut World, st: &mut Storm, me: TaskId) -> HResult {
    if st.count >= st.count_max {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    st.arg.affected_actors.clear();
    let affected = area::targets(w, st.caster, st.actor, 300, false);
    for &i in &affected {
        let b = concrete::stiff(w, st.arg.skill.clone(), i, 400);
        additions::apply(w, i, b);
    }
    magic_attack_6(w, st.caster, &affected, &mut st.arg, st.element, st.factor);
    ground::send_skill(w, st.actor, &st.arg, false);
    st.count += 1;
    Ok(())
}

/// The learned base level of `id` in the second skill table and in the reserve table.
pub(crate) fn tree_lv(w: &World, s: ActorKey, id: u32) -> [Option<u8>; 2] {
    w.pc(s).map_or([None, None], |p| [p.skills2.get(&id).map(|k| k.data.lv), p.skills_reserve.get(&id).map(|k| k.data.lv)])
}

/// `(factor, count_max)` by level, plus the learned-tree bonuses of 3036 and 3025.
fn table(w: &World, s: ActorKey, lv: u8) -> (f32, i32) {
    let (mut factor, count_max) = match lv {
        1 => (1.0f32, 3),
        2 => (1.2, 4),
        3 => (1.4, 4),
        4 => (1.6, 5),
        5 => (1.8, 5),
        _ => (1.0, 3),
    };
    for t in tree_lv(w, s, 3036).into_iter().flatten() {
        factor += match t {
            1 | 2 => 0.3,
            3 | 4 => 0.6,
            5 => 0.9,
            _ => 0.0,
        };
    }
    for t in tree_lv(w, s, 3025).into_iter().flatten() {
        factor += match t {
            2 | 3 => 0.3,
            4 | 5 => 0.6,
            _ => 0.0,
        };
    }
    (factor, count_max)
}

/// -17 when a placed skill is within 300 of the cast cell.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    blocked(w, s, arg, 300)
}

/// A storm at the cast cell; its ticker (due 0, period 500 ms) runs `count_max` Water ticks. RNG: none here.
// the PC check comes before the placement: a non-PC caster places nothing and leaves no storm behind
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let (factor, count_max) = table(w, s, lv);
    let st = Storm { caster: s, actor: s, arg: arg.partial_clone(), count: 0, count_max, factor, element: Element::Water };
    place(w, s, arg, "IcicleTempest", 500, st);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 on the mob's cell: three Water hits (k 1.0) each with Stiff, then the storm goes; a second cast nearby
    /// is refused.
    #[tokio::test(start_paused = true)]
    async fn icicle_tempest_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3264, 1, pc, Some(mob)), 0);
        let n = fx.t.w.actors.len();
        fx.script(MAG.into_iter().cycle().take(6));
        let mut a = run_at(&mut fx, 3264, 1, pc, mob, mob);
        assert_eq!(try_cast(&mut fx.t.w, pc, None, &mut a), -17);
        fx.t.advance(1000).await;
        fx.rng_args();
        let tr = core(&mut fx);
        assert_eq!(tr.iter().filter(|t| **t == mag(1, Element::Water, 1.0)).count(), 3, "{tr:?}");
        assert!(tr.contains(&apply("Stiff", mob, 400)), "{tr:?}");
        assert_eq!(fx.t.w.actors.len(), n + 1);
        fx.t.advance(500).await;
        assert_eq!(fx.t.w.actors.len(), n);
        fx.check_clean("3264");
    }

    /// The tree bonuses: `skills2` 3036 lv 5 (+0.9) and reserve 3025 lv 2 (+0.3) on lv 2 (1.2).
    #[test]
    fn icicle_tempest_tree_bonus() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mk = |id, lv| skill(id, 1).map(|mut k| {
            std::sync::Arc::make_mut(&mut k.data).lv = lv;
            k
        });
        if let (Some(a), Some(b)) = (mk(3036, 5), mk(3025, 2)) {
            let p = fx.t.w.pc_mut(pc).expect("pc");
            p.skills2.insert(3036, a);
            p.skills_reserve.insert(3025, b);
        }
        let (f, c) = table(&fx.t.w, pc, 2);
        assert_eq!(c, 4);
        assert!((f - (1.2 + 0.9 + 0.3)).abs() < 1e-6, "{f}");
    }

    /// A mob caster places nothing.
    #[test]
    fn icicle_tempest_non_pc_caster_fix() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let n = fx.t.w.actors.len();
        run_at(&mut fx, 3264, 1, mob, pc, pc);
        assert_eq!(fx.t.w.actors.len(), n);
    }
}
