//! Partner skill 7127: all shot, a ground placement that fires eight physical volleys with a freeze chance.
//! Registered ids: 7127.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::freeze};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{dead, welem};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A skill placement on the target's position and its ticker (period 350 ms, due 0, 8 ticks, the placement is
/// deleted on the ninth). RNG: none here (see [`tick`]).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // a vanished target ends the skill
    let Some((map_id, x, y)) = w.resolve(d).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let skill = arg.skill.clone().unwrap_or_default();
    let Some(actor) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = St { actor, caster: s, target: d, map_id, arg: arg.partial_clone(), count: 0 };
    Ticker::new("AllShot", st, tick).start(w, 0, 350);
}

struct St {
    actor: ActorKey,
    caster: ActorKey,
    target: ActorKey,
    map_id: u32,
    arg: SkillArg,
    count: i32,
}

/// One volley: every actor within 200 of the live target (not the placement), target included; per valid, live
/// target `can_addition_apply_default(Frozen, 40)` → `freeze(3000)`, and the target is appended to the copied
/// arg's affected list (never cleared); then `physical_attack_2` (weapon element, 4.5) and a SKILL broadcast.
/// RNG: per target `w.rnd(0, 99)` → [`physical_attack_2` draws].
fn tick(w: &mut World, st: &mut St, me: TaskId) -> HResult {
    if st.count < 8 {
        // the area is searched on the placement's map; a target that moved to another map finds nobody here
        let around = if w.resolve(st.target).is_some_and(|a| a.actor.map_id == st.map_id) {
            area::area(w, st.target, 200, true)
        } else {
            Vec::new()
        };
        let mut list = Vec::new();
        for i in around {
            if check_valid_attack_target(w, st.caster, i) && !dead(w, i) {
                list.push(i);
                // freeze roll
                if can_addition_apply_default(w, st.caster, i, DefaultAdditions::Frozen, 40) {
                    let b = freeze(w, st.arg.skill.clone(), i, 3000);
                    additions::apply(w, i, b);
                }
                st.arg.affected_actors.push(i);
            }
        }
        let e = welem(w, st.caster);
        physical_attack_2(w, st.caster, &list, &mut st.arg, e, 4.5);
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
    use crate::group04::partner::partner_support_skills::common::PHYS_PARTNER_MOB;

    /// Partner → mob: 8 ticks at 0..2450 ms, each one freeze roll (40 = no freeze) then one physical hit of k 4.5;
    /// the placement is gone at 2800 ms.
    #[tokio::test(start_paused = true)]
    async fn all_shot_trace() {
        let mut fx = SkillFixture::new();
        let (pa, mob) = (fx.partner, fx.mob);
        let mut arg = fx.arg(7127, 1, pa, mob);
        let mut draws = Vec::new();
        for _ in 0..8 {
            draws.push(40);
            draws.extend(PHYS_PARTNER_MOB);
        }
        fx.script(draws);
        fx.t.step(|w| proc(w, pa, mob, &mut arg, 1));
        fx.t.advance(2451).await;
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Task { name: "AllShot".into(), due: 0 });
        let phys = Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 4.5, def_type: 0, overload: 2 };
        assert_eq!(tr[1..], vec![phys; 8][..]);
        fx.t.advance(400).await;
        let placed = fx.t.w.actors.values().filter(|a| matches!(a.actor, lumeris_db::actor::Actor::Skill(_))).count();
        assert_eq!(placed, 0);
    }

    /// The first tick's roll 39 < 40 freezes the mob before the hit.
    #[tokio::test(start_paused = true)]
    async fn all_shot_freeze() {
        let mut fx = SkillFixture::new();
        let (pa, mob) = (fx.partner, fx.mob);
        let mut arg = fx.arg(7127, 1, pa, mob);
        let mut draws = vec![39];
        draws.extend(PHYS_PARTNER_MOB);
        fx.script(draws);
        fx.t.step(|w| proc(w, pa, mob, &mut arg, 1));
        fx.t.advance(1).await;
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr[1], Tr::Apply { name: "Frozen".into(), target: mob, life: 3000 });
    }
}
