//! Cabalist skill Chop Mark: a visual-only mark on the ground.
//! Registered ids: 3166.

use lumeris_map_core::HResult;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

struct St {
    s: ActorKey,
    actor: ActorKey,
    lifetime: i32,
}

/// Places a skill actor at the cast cell and adds it to the caster's slaves; a task (due 0, period 1000) counts
/// `5000*lv` ms down and then deletes it. No damage. RNG: none.
// the mark goes on the caster's map, so a missing target does not matter
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(map_id), Some((x, y))) = (w.resolve(s).map(|a| a.actor.map_id), area::ground(w, s, arg)) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    if let Ok(a) = w.actor_mut(s) {
        a.slaves.push(actor);
    }
    Ticker::new("ChopMark", St { s, actor, lifetime: 5000 * i32::from(lv) }, tick).start(w, 0, 1000);
}

/// Task tick: counts the lifetime down, then removes the mark.
// the removed mark also leaves the caster's slave list
fn tick(w: &mut World, st: &mut St, me: TaskId) -> HResult {
    if st.lifetime > 0 {
        st.lifetime -= 1000;
        return Ok(());
    }
    w.deactivate_task(me);
    ground::remove(w, st.actor);
    if let Ok(a) = w.actor_mut(st.s) {
        a.slaves.retain(|&k| k != st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1: the mark is a slave of the caster for 5 s, then deleted and dropped from the list.
    #[tokio::test(start_paused = true)]
    async fn chop_mark_lv1_trace_and_slave() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 3166, 1, pc, Some(mob)), 0);
        run_at(&mut fx, 3166, 1, pc, mob, mob);
        assert_eq!(fx.trace(), [Tr::Task { name: "ChopMark".into(), due: 0 }]);
        let mark = fx.t.w.actor(pc).expect("pc").slaves[0];
        assert!(fx.t.w.resolve(mark).is_some());
        fx.t.advance(4999).await;
        assert!(fx.t.w.resolve(mark).is_some());
        fx.t.advance(1).await;
        assert!(fx.t.w.resolve(mark).is_none());
        assert!(fx.t.w.actor(pc).expect("pc").slaves.is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3166");
    }
}
