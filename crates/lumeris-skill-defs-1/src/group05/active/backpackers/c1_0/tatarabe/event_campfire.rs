//! Tatarabe skill 2200 (and event variants): a campfire that heals nearby players.
//! Registered ids: 2200, 9102, 9105, 9109, 9126, 9127, 9139, 9157, 9163, 9174, 9178, 9182, 9185.

use lumeris_db::actor::Actor;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::fix_attack_2;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor at the cast cell (`HandlerKind::Null`), then starts the heal ticker: first tick after
/// 1000 ms, period 5000 ms, lifetime 60000 ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // without a skill on the arg nothing is placed
    let Some(skill) = arg.skill.clone() else { return };
    let (Some((x, y)), Some(map_id)) = (area::ground(w, s, arg), w.resolve(d).map(|a| a.actor.map_id)) else { return };
    let Some(placement) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Campfire { s, placement, arg: arg.partial_clone(), lifetime: 60000 };
    Ticker::new("Activator", st, tick).start(w, 1000, PERIOD_MS);
}

const PERIOD_MS: i32 = 5000;

struct Campfire {
    s: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    lifetime: i32,
}

/// While lifetime is left, heals every PC, pet or shadow within 200 of the placement (no faction check) with
/// `fix_attack_2(list, Holy, -10 * lv)` and sends one SKILL packet from the placement; then stops the ticker and
/// deletes the placement. RNG: [`fix_attack_2` draws].
// intentional: an empty list re-sends the previous SKILL state, and more than 10 targets take the area damage path
// (matk multiplier)
fn tick(w: &mut World, st: &mut Campfire, me: TaskId) -> HResult {
    if st.lifetime > 0 {
        st.lifetime -= PERIOD_MS;
        // the heal is a plain negative value (no unsigned wrap)
        let Some(lv) = st.arg.skill.as_ref().map(|s| i32::from(s.level)) else { return Ok(()) };
        let heal = 10 * lv;
        let list: Vec<_> = area::area(w, st.placement, 200, false)
            .into_iter()
            .filter(|&a| w.resolve(a).is_some_and(|m| matches!(m.actor, Actor::Pc(_) | Actor::Pet(_) | Actor::Shadow(_))))
            .collect();
        fix_attack_2(w, st.s, &list, &mut st.arg, Element::Holy, -heal as f32);
        ground::send_skill(w, st.placement, &st.arg, false);
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 at the PC's cell: 12 heal ticks (1 s, 6 s, …, 56 s) of fixed damage -10 on the PC, deleted at 61 s.
    #[tokio::test(start_paused = true)]
    async fn event_campfire_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(&fx, 2200, 1, pc, mob);
        (a.x, a.y) = PC_CELL;
        let e = entry(2200);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut a, 1));
        let [p] = placed(&fx)[..] else { panic!("one placement") };
        assert_eq!(fx.t.w.actor(p).map(|a| (a.x, a.y)).ok(), Some(PC_POS));
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 1000 }]);
        fx.t.advance(1000).await;
        let first = fx.trace();
        assert_eq!(first.first(), Some(&Tr::Fix { dmg: -10 }), "{first:?}");
        fx.t.advance(55_000).await;
        assert_eq!(fx.trace().iter().filter(|t| matches!(t, Tr::Fix { .. })).count(), 11);
        fx.t.advance(4999).await;
        assert_eq!(placed(&fx).len(), 1);
        fx.t.advance(1).await;
        assert!(placed(&fx).is_empty());
        assert!(fx.trace().iter().all(|t| !matches!(t, Tr::Fix { .. })));
        fx.check_clean("2200 lv1");
    }
}
