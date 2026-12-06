//! Farmer skill 2196: a healing tree placed on the ground.
//! Registered ids: 2196.

use lumeris_db::actor::Actor;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

const TREE_MOB: u32 = 30480000;
const PERIOD_MS: i32 = 1000;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor at the cast cell and the visual tree mob `spawn_mob(30480000, x, y, 2500, s)` (not a
/// slave), then starts the heal ticker: first tick after 1000 ms, period 1000 ms, lifetime `5000 * lv` ms.
/// RNG: [`spawn_mob` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // without a skill on the arg nothing is placed
    let Some(skill) = arg.skill.clone() else { return };
    let (Some((x, y)), Some(map_id)) = (area::ground(w, s, arg), w.resolve(d).map(|a| a.actor.map_id)) else { return };
    let Some(placement) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let mob = spawn_mob(w, map_id, TREE_MOB, x, y, 2500, Some(s));
    let st = Tree { s, placement, mob, arg: arg.partial_clone(), lifetime: 5000 * i32::from(lv) };
    Ticker::new("Activator", st, tick).start(w, 1000, PERIOD_MS);
}

struct Tree {
    s: ActorKey,
    placement: ActorKey,
    mob: Option<ActorKey>,
    arg: SkillArg,
    lifetime: i32,
}

/// Clears the affected actors; while lifetime is left, every PC, pet or shadow within 200 of the placement (no
/// faction check) gets `fix_attack_1(s, act, Holy, -10 * lv)` followed by a SKILL packet from the placement, then
/// `arg.init()`; once the lifetime is used up, stops the ticker and deletes the placement and the tree mob.
/// RNG: [`fix_attack_1` draws per healed actor].
fn tick(w: &mut World, st: &mut Tree, me: TaskId) -> HResult {
    // without a skill on the arg the heal is 0; the placement still expires
    let heal = st.arg.skill.as_ref().map_or(0, |s| 10 * i32::from(s.level));
    st.arg.affected_actors.clear();
    if st.lifetime > 0 {
        st.lifetime -= PERIOD_MS;
        for act in area::area(w, st.placement, 200, false) {
            if w.resolve(act).is_some_and(|m| matches!(m.actor, Actor::Pc(_) | Actor::Pet(_) | Actor::Shadow(_))) {
                fix_attack_1(w, st.s, act, &mut st.arg, Element::Holy, -heal as f32);
                ground::send_skill(w, st.placement, &st.arg, false);
            }
        }
        st.arg.init();
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
        // a tree mob that died earlier is already gone
        if let Some(mob) = st.mob {
            ground::remove(w, mob);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 at the PC's cell: 5 heal ticks (1 s .. 5 s) of fixed damage -10 on the PC (the mob is not healed), deleted at
    /// 6 s.
    #[tokio::test(start_paused = true)]
    async fn healing_tree_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(&fx, 2196, 1, pc, mob);
        (a.x, a.y) = PC_CELL;
        let e = entry(2196);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut a, 1));
        let [p] = placed(&fx)[..] else { panic!("one placement") };
        assert_eq!(fx.t.w.actor(p).map(|a| (a.x, a.y)).ok(), Some(PC_POS));
        fx.trace();
        fx.t.advance(5000).await;
        assert_eq!(fx.trace().iter().filter(|t| **t == Tr::Fix { dmg: -10 }).count(), 5);
        fx.t.advance(999).await;
        assert_eq!(placed(&fx).len(), 1);
        fx.t.advance(1).await;
        assert!(placed(&fx).is_empty());
        assert!(fx.trace().iter().all(|t| !matches!(t, Tr::Fix { .. })));
        fx.check_clean("2196 lv1");
    }
}
