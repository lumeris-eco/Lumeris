//! Hawkeye skill 2507: Point Rain, a rain of arrows around the target over several ticks.
//! Registered ids: 2507.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{check_pc_long_attack, check_valid_attack_target, pc_arrow_and_bullet_down};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

const COUNTS: [u32; 6] = [0, 4, 7, 8, 10, 15];

/// The `check_pc_long_attack` result for `level` ammunition.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    check_pc_long_attack(w, s, i32::from(arg.skill.as_ref().map_or(0, |k| k.level)))
}

/// A PC spends `level` ammunition at once; a field actor is placed on `d` and a ticker (due 0, period 300 ms) runs
/// `COUNTS[level]` rains, each one physical attack on the valid, not-dead targets of `area::area(d, 100 or 200)` with
/// the weapon element and `1.54 + 0.16 * level`; then the field goes. RNG: none at cast.
// a level of 6 or more is past the table and places nothing
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_ok() {
        pc_arrow_and_bullet_down(w, s, i32::from(lv));
    }
    let Some(&count_max) = COUNTS.get(usize::from(lv)) else { return };
    let Some((map_id, x, y)) = w.resolve(d).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Rain { caster: s, d, actor, arg: arg.partial_clone(), count: 0, count_max, factor: 1.54f32 + 0.16f32 * f32::from(lv) };
    Ticker::new("PointRain", st, tick).start(w, 0, 300);
}

struct Rain {
    caster: ActorKey,
    d: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    count: u32,
    count_max: u32,
    factor: f32,
}

/// The radius is 100 at skill level 1 or 3, else 200, around the live target (not the field).
/// RNG: [`physical_attack_2` draws].
// intentional: the odd radius rule and the target-centred query are what the client shows
fn tick(w: &mut World, st: &mut Rain, me: TaskId) -> HResult {
    if st.count >= st.count_max {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    let r = if matches!(st.arg.skill.as_ref().map_or(0, |k| k.level), 1 | 3) { 100 } else { 200 };
    let dead = |w: &World, i: ActorKey| w.resolve(i).is_some_and(|a| a.actor.buff.test(BuffFlag::Dead));
    let affected: Vec<ActorKey> =
        area::area(w, st.d, r, true).into_iter().filter(|&i| check_valid_attack_target(w, st.caster, i) && !dead(w, i)).collect();
    let e = weapon_element(w, st.caster);
    physical_attack_2(w, st.caster, &affected, &mut st.arg, e, st.factor);
    ground::send_skill(w, st.actor, &st.arg, false);
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn point_rain_try_cast_needs_a_long_weapon() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_only(&mut fx, 2507, pc, Some(mob), 1), -5);
    }

    /// lv 1: four rains at 0, 300, 600, 900 ms on the mob (k 1.7), the actor goes at the fifth tick.
    #[tokio::test(start_paused = true)]
    async fn point_rain_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.repeat(4));
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2507, pc, mob, 1);
        assert_eq!(fx.trace(), [Tr::Task { name: "PointRain".into(), due: 0 }]);
        let rain = fx.t.w.actors.values().find(|a| matches!(a.actor, lumeris_db::actor::Actor::Skill(_))).map(|a| a.rt.key);
        fx.t.advance(1_000).await;
        fx.rng_args();
        let phys = fx.trace().iter().filter(|t| matches!(t, Tr::Phys { n: 1, atk_bonus, .. } if (*atk_bonus - 1.7).abs() < 1e-5)).count();
        assert_eq!(phys, 4);
        fx.t.advance(300).await;
        assert!(fx.t.w.resolve(rain.expect("rain")).is_none());
    }

    /// Level 6 places nothing.
    #[test]
    fn point_rain_lv6_places_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2507, pc, mob, 6);
        assert!(fx.trace().is_empty());
    }
}
