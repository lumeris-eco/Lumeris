//! Bard Session (Bard): a performance that keeps confusing and lulling enemies around the caster.
//! Registered ids: 2315.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::additions::concrete::{confuse, sleep};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::{Ticker, area, default_buff, ground};
use lumeris_skill::prelude::*;

use super::change_music::strings;

/// Needs strings (see `strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// State of the performance ticker.
struct Activator {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    rate1: i32,
    rate2: i32,
    times: i32,
    count: i32,
}

/// A placement at the cast cell, the performance ticker (due 0, period 2000 ms, `lv + 3` ticks) and the
/// "BardSession_Caster" buff for 2000 ms on the caster (`Playing`). RNG: none here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the placement goes on the caster's map, so a missing target is no problem
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let lv = i32::from(lv);
    let st = Activator { s, actor, arg: arg.partial_clone(), rate1: 2 + 4 * lv, rate2: 6 + 4 * lv, times: lv + 3, count: 0 };
    Ticker::new("Activator", st, tick).start(w, 0, 2000);
    let b = default_buff(arg.skill.clone(), "BardSession_Caster", 2000, 2000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, s, b);
}

fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Playing, true);
    bc(w, a);
}

fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Playing, false);
    bc(w, a);
}

/// While `count < times`: each valid target within 150 of the caster (itself excluded) rolls `Confuse` at `rate1`
/// (→ `confuse` 5000 ms), then `Sleep` at `rate2` (→ `sleep` 5000 ms); SKILL from the placement. Then the ticker
/// stops and the placement is deleted. RNG: two draws `next(0, 99)` per target per tick (confuse, then sleep).
// intentional: the area follows the caster, not the placement
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    if st.count < st.times {
        for act in area::area(w, st.s, 150, false) {
            if check_valid_attack_target(w, st.s, act) {
                // confuse draw
                if can_addition_apply_default(w, st.s, act, DefaultAdditions::Confuse, st.rate1) {
                    let b = confuse(w, st.arg.skill.clone(), act, 5000);
                    additions::apply(w, act, b);
                }
                // sleep draw
                if can_addition_apply_default(w, st.s, act, DefaultAdditions::Sleep, st.rate2) {
                    let b = sleep(w, st.arg.skill.clone(), act, 5000);
                    additions::apply(w, act, b);
                }
            }
        }
        ground::send_skill(w, st.actor, &st.arg, false);
        st.count += 1;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 1: 4 ticks of 2 draws on the mob (rates 6 / 10); the first tick hits both, the others miss; the placement
    /// is deleted at the 5th tick.
    #[tokio::test(start_paused = true)]
    async fn bard_session_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast_at_pc(&mut fx, 2315, pc, pc, 1).0, -5);
        give_strings(&mut fx);
        fx.script([5, 9, 6, 10, 99, 99, 99, 99]);
        assert_eq!(cast_at_pc(&mut fx, 2315, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }, apply("BardSession_Caster", pc, 2000)]);
        assert!(flag(&fx, pc, BuffFlag::Playing));
        fx.t.advance(0).await;
        assert!(additions::has(&fx.t.w, mob, "Confuse"));
        assert!(additions::has(&fx.t.w, mob, "Sleep"));
        fx.t.advance(6_000).await;
        assert_eq!(fx.rng_args(), [(0, 99); 8]);
        assert_eq!(placements(&fx), 1);
        fx.t.advance(2_000).await;
        assert_eq!(placements(&fx), 0);
        fx.check_clean("2315");
    }
}
