//! Partner skill 20206: come on, a fire placement that stiffens and burns enemies around it.
//! Registered ids: 20206.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// -17 when a skill placement stands within 300 of the target cell.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let (Some((x, y)), Some(map_id)) = (area::ground(w, s, arg), w.resolve(s).map(|a| a.actor.map_id)) else { return 0 };
    if check_actor_skill_in_range(w, map_id, x, y, 300) { -17 } else { 0 }
}

/// A skill placement at the target cell and its ticker (period 1000 ms, due 0, count 1 → 4 ticks, the placement
/// is deleted on the fifth). RNG: none here (see [`tick`]).
// any caster type works: the ticker never needs the caster to be a partner
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let skill = arg.skill.clone().unwrap_or_default();
    let Some(actor) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = St { actor, caster: s, arg: arg.partial_clone(), count: 1 };
    Ticker::new("ComeOn", st, tick).start(w, 0, 5000 / 5);
}

struct St {
    actor: ActorKey,
    caster: ActorKey,
    arg: SkillArg,
    count: i32,
}

/// One tick: every valid target within 300 of the placement gets `stiff(400)`, then
/// `magic_attack_6(caster, list, Fire, 1.0)` and a SKILL broadcast. RNG: [`magic_attack_6` draws] per tick.
fn tick(w: &mut World, st: &mut St, me: TaskId) -> HResult {
    if st.count < 5 {
        st.arg.affected_actors.clear();
        let mut list = Vec::new();
        for i in area::area(w, st.actor, 300, false) {
            if check_valid_attack_target(w, st.caster, i) {
                let b = stiff(w, st.arg.skill.clone(), i, 400);
                additions::apply(w, i, b);
                list.push(i);
            }
        }
        magic_attack_6(w, st.caster, &list, &mut st.arg, Element::Fire, 1.0);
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
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::relement;

    fn arg_at_mob(fx: &SkillFixture) -> SkillArg {
        let info = fx.t.w.maps[&fx.t.w.actor(fx.mob).unwrap().map_id].info;
        let mut arg = fx.arg(20206, 1, fx.partner, fx.mob);
        arg.x = pos_x16to8(MOB_POS.0, info.width);
        arg.y = pos_y16to8(MOB_POS.1, info.height);
        arg
    }

    /// Partner casts at the mob's cell: 4 ticks (t = 0, 1, 2, 3 s) of stiff + magic hit on the mob, then the
    /// placement goes.
    #[tokio::test(start_paused = true)]
    async fn come_on_trace() {
        let mut fx = SkillFixture::new();
        let (pa, mob) = (fx.partner, fx.mob);
        let mut arg = arg_at_mob(&fx);
        fx.script([0; 4]);
        fx.t.step(|w| proc(w, pa, mob, &mut arg, 1));
        fx.t.advance(3500).await;
        assert_eq!(fx.rng_args(), [(0, 0); 4]);
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Task { name: "ComeOn".into(), due: 0 });
        let tick = [Tr::Apply { name: "Stiff".into(), target: mob, life: 400 }, Tr::Magic { n: 1, element: Element::Fire as u8, k: 1.0 }, relement()];
        assert_eq!(tr[1..], tick.iter().cycle().take(12).cloned().collect::<Vec<_>>()[..]);
        let placed = fx.t.w.actors.values().filter(|a| matches!(a.actor, lumeris_db::actor::Actor::Skill(_))).count();
        assert_eq!(placed, 1);
        fx.t.advance(1000).await;
        let placed = fx.t.w.actors.values().filter(|a| matches!(a.actor, lumeris_db::actor::Actor::Skill(_))).count();
        assert_eq!(placed, 0);
        fx.check_clean("20206");
    }

    /// `try_cast`: -17 while a placement stands within 300 of the cell.
    #[test]
    fn come_on_try_cast() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut arg = arg_at_mob(&fx);
        assert_eq!(fx.t.step(|w| try_cast(w, pc, None, &mut arg)), 0);
        fx.t.step(|w| ground::place(w, Default::default(), pc, lumeris_map_core::testkit::FIXTURE_MAP, MOB_POS.0, MOB_POS.1, HandlerKind::Null, 0));
        assert_eq!(fx.t.step(|w| try_cast(w, pc, None, &mut arg)), -17);
    }

    /// A PC caster ticks like a partner.
    #[tokio::test(start_paused = true)]
    async fn come_on_pc_caster() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = arg_at_mob(&fx);
        fx.script([0, 6000]);
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 1));
        fx.t.advance(1).await;
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
    }
}
