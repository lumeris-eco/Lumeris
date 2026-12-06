//! Assassin skill ScatterPoison: a poison cloud placed on the caster's cell.
//! Registered ids: 2142.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{take_one, weapon_element};

const TIMES: [i32; 6] = [0, 50, 30, 25, 22, 20];

/// -17 when `check_actor_skill_in_range(s, 300)` finds another placed skill; then takes one poison 10000302,
/// else -2.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return -17 };
    if check_actor_skill_in_range(w, map_id, x, y, 300) {
        return -17;
    }
    if take_one(w, s, 10000302) { 0 } else { -2 }
}

/// A non-stackable placed skill on the caster's cell and a ticker task (due 0, period `lifetime/times`).
/// RNG: none here (the tick's `fix_attack_1` draws).
// Level 6 (past the table) and level 0 (`times` 0, which would divide by zero) are checked before anything is
// placed, so no placement is ever left on the map without its ticker.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(&times) = TIMES.get(usize::from(lv)).filter(|&&t| t > 0) else { return };
    let Some(skill) = arg.skill.clone() else { return };
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(actor) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let lifetime = 35000 - 5000 * i32::from(lv);
    let period = lifetime / times;
    let st = State { actor, caster: s, arg: arg.partial_clone(), factor: 0.02f32 * f32::from(lv), times, lifetime, period };
    Ticker::new("Activator", st, tick).start(w, 0, period);
}

struct State {
    actor: ActorKey,
    caster: ActorKey,
    arg: SkillArg,
    factor: f32,
    times: i32,
    lifetime: i32,
    period: i32,
}

/// While hits and lifetime remain: `fix_attack_1(caster, t, max_hp * k)` (truncated to u32) + SKILL from the
/// placement for each valid target within 200 of the placement, the hit budget shared across ticks; then the
/// placement is deleted. RNG: [`fix_attack_1` draws per hit].
// A caster gone from the world hits nothing; the lifetime still runs down.
fn tick(w: &mut World, st: &mut State, me: TaskId) -> HResult {
    if st.times > 0 && st.lifetime > 0 {
        let s = st.caster;
        let list = area::area(w, st.actor, 200, false);
        let hit: Vec<ActorKey> = list.into_iter().filter(|&t| check_valid_attack_target(w, s, t)).collect();
        if let Some(max_hp) = w.resolve(s).map(|a| a.actor.max_hp) {
            let hp = lumeris_map_core::combat::numcast::cast_u32_f32(max_hp as f32 * st.factor);
            let element = weapon_element(w, s);
            for t in hit {
                if st.times > 0 {
                    fix_attack_1(w, s, t, &mut st.arg, element, hp as f32);
                    ground::send_skill(w, st.actor, &st.arg, false);
                    st.times -= 1;
                }
            }
        }
        st.lifetime -= st.period;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 5: period 500, 20 hits budget; the first tick (due 0) fix-attacks the mob for `1000 * (0.02 * 5)` in f32,
    /// truncated to u32 = 99.
    #[tokio::test(start_paused = true)]
    async fn scatter_poison_lv5_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(pc).expect("pc").max_hp = 1000;
        proc_only(&mut fx, 2142, pc, mob, 5);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        fx.t.advance(1).await;
        let t = fx.trace();
        assert!(t.contains(&Tr::Fix { dmg: 99 }), "{t:?}");
        // 10000 ms / 500 = 20 ticks, then the placement goes away
        fx.t.advance(10_600).await;
        let skills = |fx: &SkillFixture| {
            let a = fx.t.w.actor(pc).expect("pc");
            let near = area::area_xy(&fx.t.w, a.map_id, a.x, a.y, 100, true);
            near.into_iter().filter(|&k| matches!(fx.t.w.actor(k), Ok(lumeris_db::actor::Actor::Skill(_)))).count()
        };
        assert_eq!(skills(&fx), 0);
    }

    #[test]
    fn scatter_poison_try_cast_no_item() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2142, pc, mob, 1).0, -2);
    }

    /// Level 6 is past the table: nothing is placed.
    #[test]
    fn scatter_poison_lv6_places_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2142, pc, mob, 6);
        assert!(fx.trace().is_empty());
    }

    /// Level 0 (`times` 0, `lifetime / times` would divide by zero): no panic, nothing placed.
    #[test]
    fn scatter_poison_lv0_places_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2142, pc, mob, 0);
        assert!(fx.trace().is_empty());
    }
}
