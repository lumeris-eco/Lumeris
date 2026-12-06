//! Cabalist skill 3021: Sleep Cloud, a placed cloud that rolls Sleep every second.
//! Registered ids: 3021.

use lumeris_db::skill::Skill;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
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
    skill: Option<Skill>,
    rate: i32,
    count: i32,
}

/// Places a skill actor at the cast cell; its ticker (due 0, period 1000 ms) rolls Sleep on the valid targets
/// within 150 for 15 ticks, the 16th removes it.
/// RNG: per tick, per valid target in area order: one Sleep roll `rnd(0, 99)`.
// the cloud goes on the caster's map, so a cast without a target works
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(map_id), Some((x, y))) = (w.resolve(s).map(|a| a.actor.map_id), area::ground(w, s, arg)) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = St { s, actor, skill: arg.skill.clone(), rate: 10 + 10 * i32::from(lv), count: 0 };
    Ticker::new("SleepCloud", st, tick).start(w, 0, 1000);
}

/// One tick: after 15 ticks stops the task and removes the cloud; otherwise rolls Sleep (5000 ms) on each valid
/// target within 150.
fn tick(w: &mut World, st: &mut St, me: TaskId) -> HResult {
    if st.count >= 15 {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    for act in area::targets(w, st.s, st.actor, 150, false) {
        // the Sleep roll
        if can_addition_apply_default(w, st.s, act, DefaultAdditions::Sleep, st.rate) {
            let b = concrete::sleep(w, st.skill.clone(), act, 5000);
            additions::apply(w, act, b);
        }
    }
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 on the mob's cell: 15 ticks roll Sleep (rate 20) on the mob, the 16th deletes the cloud.
    #[tokio::test(start_paused = true)]
    async fn sleep_cloud_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3021, 1, pc, Some(mob)), 0);
        fx.script([19]);
        run_at(&mut fx, 3021, 1, pc, mob, mob);
        fx.t.advance(0).await;
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(core(&mut fx), [Tr::Task { name: "SleepCloud".into(), due: 0 }, apply("Sleep", mob, 5000)]);
        let n = fx.t.w.actors.len();
        fx.script([99; 14]);
        fx.t.advance(14_000).await;
        fx.rng_args();
        assert_eq!(fx.t.w.actors.len(), n);
        fx.t.advance(1000).await;
        assert_eq!(fx.t.w.actors.len(), n - 1);
        fx.check_clean("3021");
    }
}
