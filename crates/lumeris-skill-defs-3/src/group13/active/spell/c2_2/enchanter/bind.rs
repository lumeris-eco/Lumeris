//! Bind: a placed earth field meant to slow the actors around it; needs an earth tile.
//! Registered ids: 3155.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use super::acid_mist::{ground_check, ground_ok};

/// Needs an earth tile at the cast cell (`ground_check`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    ground_check(w, s, arg, Element::Earth)
}

/// State of the Bind ticker.
struct Activator {
    actor: ActorKey,
    arg: SkillArg,
    rate: i32,
    lifetime: i32,
}

/// Re-checks the earth tile, places an actor at the cast cell and starts the ticker (due 0, period 1000 ms, life
/// 5000 + 5000 * lv ms). No random draws here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the placement uses the caster's map, so a missing target is harmless
    let Some(map_id) = ground_ok(w, s, arg, Element::Earth) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let lv = i32::from(lv);
    // the ticker keeps its own copy of the cast arg
    let st = Activator { actor, arg: arg.partial_clone(), rate: 5 + 5 * lv, lifetime: 5000 + 5000 * lv };
    Ticker::new("Activator", st, tick).start(w, 0, 1000);
}

/// While `lifetime > 0`: `lifetime -= 1000`; every actor of `area(actor, 300, false)` that is a valid attack target
/// of the placement rolls `SlowFoot` and on success gets `move_speed_down` for the remaining `lifetime`; then the
/// skill packet from the placement. Afterwards the task stops and the placement is removed. Random draws: one
/// `(0, 99)` roll per valid target (in practice none, see below).
// intentional: `check_valid_attack_target` with the placement as attacker is always false, so nobody is ever slowed
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    if st.lifetime > 0 {
        st.lifetime -= 1000;
        for i in area::area(w, st.actor, 300, false) {
            if check_valid_attack_target(w, st.actor, i) && can_addition_apply_default(w, st.actor, i, DefaultAdditions::SlowFoot, st.rate) {
                let b = move_speed_down(w, st.arg.skill.clone(), i, st.lifetime);
                additions::apply(w, i, b);
            }
        }
        ground::send_skill(w, st.actor, &st.arg, false);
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

    /// lv 1 at the PC: 10 ticks, nobody slowed (the placement is never a valid attacker), no draws; deleted at the
    /// 11th tick.
    #[tokio::test(start_paused = true)]
    async fn bind_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        set_elem(&mut fx, Element::Earth, 0);
        assert_eq!(cast_at_pc(&mut fx, 3155, pc, pc, 1).0, -12);
        set_elem(&mut fx, Element::Earth, 5);
        assert_eq!(cast_at_pc(&mut fx, 3155, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        fx.t.advance(0).await;
        fx.t.advance(9_000).await;
        assert!(!additions::has(&fx.t.w, mob, "MoveSpeedDown"));
        assert!(fx.rng_args().is_empty());
        assert_eq!(placements(&fx), 1);
        fx.t.advance(1_000).await;
        assert_eq!(placements(&fx), 0);
        assert_eq!(cast_at_pc(&mut fx, 3155, pc, pc, 1).0, 0);
        assert_eq!(cast_at_pc(&mut fx, 3155, pc, pc, 1).0, -17);
        fx.check_clean("3155");
    }
}
