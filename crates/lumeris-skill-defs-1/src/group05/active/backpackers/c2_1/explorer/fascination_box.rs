//! Explorer skill 2478: fascination box, a summoned box that explodes after 4 s.
//! Registered ids: 2478.

use std::sync::Arc;

use lumeris_db::mob::MobType;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::{AttackResult, DefType, calc_damage_1, fix_attack_1};
use lumeris_map_core::combat::skill_util::show_vessel;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::{Ticker, area, summon};
use lumeris_skill::prelude::*;

const BOX_MOB: u32 = 90010037;
const FACTORS: [f32; 4] = [0.0, 2.0, 3.0, 4.0];
const LIFETIME_MS: i32 = 4000;

/// Fewer than 5 slaves → 0, else 13.
// intentional: 13 is positive, so the slave cap never blocks the cast
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if w.resolve(s).map_or(0, |a| a.actor.slaves.len()) < 5 { 0 } else { 13 }
}

/// `k = FACTORS[lv]`; spawns mob 90010037 at the caster's cell as its slave, typed NONE_NOTOUCH with matk
/// 2000..2800; the box's ticker explodes it after 4000 ms. RNG: [`spawn_mob` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level above 3 has no factor entry: nothing happens
    let Some(&factor) = FACTORS.get(usize::from(lv)) else { return };
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    // a failed spawn leaves no box
    let Some(bx) = spawn_mob(w, map_id, BOX_MOB, x, y, 0, Some(s)) else { return };
    if let Ok(a) = w.actor_mut(bx) {
        // the type override goes on this box's own copy of the mob data, never on the shared template
        if let Some(bd) = a.as_mob_mut().and_then(|m| m.base_data.as_mut()) {
            Arc::make_mut(bd).mob_type = MobType::NONE_NOTOUCH;
        }
        (a.status.min_matk, a.status.max_matk) = (2000, 2800);
    }
    if let Ok(a) = w.actor_mut(s) {
        a.slaves.push(bx);
    }
    arm(w, s, bx, arg.clone(), factor);
}

/// Starts the box's ticker: it fires once, 4000 ms after arming, and explodes the box.
fn arm(w: &mut World, s: ActorKey, bx: ActorKey, arg: SkillArg, factor: f32) -> TaskId {
    Ticker::new("Activator", BoxSt { s, bx, arg, factor }, explode).start(w, LIFETIME_MS, LIFETIME_MS)
}

struct BoxSt {
    s: ActorKey,
    bx: ActorKey,
    arg: SkillArg,
    factor: f32,
}

/// show-effect 5345 on the box; for every valid target of the box within 200 of it (`area::targets`):
/// `dmg = calc_damage_1(false, box, act, MDef, Neutral, 0, k)`, `fix_attack_1(box, act, Neutral, dmg)`,
/// `show_vessel(act, dmg)`; then the task stops and the box is deleted.
/// RNG: per target [`calc_damage_1` draws] → [`fix_attack_1` draws].
// The box (no drops, no exp) leaves the caster's slave list and the map exactly once, with no death handling, so a
// box killed earlier never dies a second time.
fn explode(w: &mut World, st: &mut BoxSt, me: TaskId) -> HResult {
    w.deactivate_task(me);
    if w.resolve(st.bx).is_some() {
        send_effect(w, st.bx, 5345);
        for act in area::targets(w, st.bx, st.bx, 200, false) {
            let dmg =
                calc_damage_1(w, false, st.bx, act, Some(&mut st.arg), DefType::MDef, Element::Neutral, 0, st.factor, 0.0);
            fix_attack_1(w, st.bx, act, &mut st.arg, Element::Neutral, dmg as f32);
            show_vessel(w, act, dmg, 0, 0, AttackResult::Hit);
        }
    }
    summon::delete_slave(w, st.s, st.bx);
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: the fixture data has no box mob, so the spawn fails: no slave, no task.
    #[test]
    fn fascination_box_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2478, pc, mob, 1).0, 0);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2478 lv1");
    }

    /// The armed box (here the fixture mob as the PC's slave) explodes once at 4000 ms on every valid target around
    /// it, then leaves the slave list and the map.
    #[tokio::test(start_paused = true)]
    async fn fascination_box_explodes_once() {
        let mut fx = SkillFixture::new();
        let (pc, bx) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.actor_mut(pc) {
            p.slaves.push(bx);
        }
        let a = arg(&fx, 2478, 1, pc, bx);
        fx.t.step(|w| arm(w, pc, bx, a, 2.0));
        fx.trace();
        fx.t.advance(3999).await;
        assert!(fx.t.w.resolve(bx).is_some());
        fx.t.advance(1).await;
        assert!(fx.t.w.resolve(bx).is_none());
        assert!(fx.t.w.actor(pc).is_ok_and(|p| p.slaves.is_empty()));
        assert!(matches!(fx.trace().first(), Some(Tr::Area { r: 200, .. })));
        fx.check_clean("2478 explode");
    }

    /// Five slaves: `try_cast` returns 13, which is still a success.
    #[test]
    fn fascination_box_try_cast_cap_is_positive() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.actor_mut(pc) {
            p.slaves = vec![summon::NULL_SLAVE; 5];
        }
        let mut a = arg(&fx, 2478, 1, pc, mob);
        let e = entry(2478);
        assert_eq!(fx.t.step(|w| (e.try_cast)(w, pc, Some(mob), &mut a)), 13);
    }
}
