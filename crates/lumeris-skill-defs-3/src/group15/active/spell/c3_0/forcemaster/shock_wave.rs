//! Force Master skill 3418: Shock Wave, a hidden body near the caster that keeps firing projectiles at the target.

use lumeris_db::actor::{Actor, ActorSkill};
use lumeris_db::global::ActorType;
use lumeris_db::skill::Skill;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::{AttackResult, DefType, calc_damage_1, cause_damage};
use lumeris_map_core::combat::skill_util::{path_interrupt, show_vessel};
use lumeris_map_core::events::MoveType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{current_key, drop_actor, insert_actor, register_actor};
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_map_core::world::spatial::distance;
use lumeris_map_core::world::visibility::on_actor_visibility_change;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use lumeris_map_core::combat::numcast::cast_i16;

const RANGE: [i16; 5] = [550, 650, 750, 850, 950];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places an invisible body at the caster `± rnd(-5, 5)` and starts the wave ticker, due 100 ms; per lv
/// (factor, count_max, period) = (.25, 4, 1000), (.5, 6, 800), (.75, 10, 700), (1, 12, 400), (1.25, 16, 100); other
/// levels (1, 3, 1000). RNG: `rnd(-5, 5)` x → `rnd(-5, 5)` y (then see [`tick`]).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(skill) = arg.skill.clone() else { return };
    let Some((map_id, x, y)) = pos(w, s) else { return };
    let vx = w.rnd(-5, 5); // first draw: x offset
    let vy = w.rnd(-5, 5); // second draw: y offset
    let (bx, by) = (x.wrapping_add(cast_i16(vx)), y.wrapping_add(cast_i16(vy)));
    let Some(body) = spawn(w, skill, s, map_id, bx, by, true) else { return };
    let (factor, count_max, period) = match lv {
        1 => (0.25, 4, 1000),
        2 => (0.5, 6, 800),
        3 => (0.75, 10, 700),
        4 => (1.0, 12, 400),
        5 => (1.25, 16, 100),
        _ => (1.0, 3, 1000),
    };
    // any caster kind works: the ticker needs nothing PC-specific, so a mob caster fires too and never leaves the
    // body behind
    let st = Wave { s, d, body, arg: arg.partial_clone(), lv, count: 0, count_max, factor };
    Ticker::new("ActivatorA", st, tick).start(w, 100, period);
}

/// A skill actor for `skill` owned by `caster` at `(x, y)` with `HandlerKind::Null`, registered,
/// `invisible = hidden`, shown.
fn spawn(w: &mut World, skill: Skill, caster: ActorKey, map_id: u32, x: i16, y: i16, hidden: bool) -> Option<ActorKey> {
    let mut a = Actor::Skill(Box::new(ActorSkill::new(skill, caster)));
    a.map_id = map_id;
    a.x = x;
    a.y = y;
    if !hidden {
        a.set_speed(1000);
    }
    let k = insert_actor(w, a, HandlerKind::Null);
    if !register_actor(w, k, map_id) {
        drop_actor(w, k);
        return None;
    }
    let k = current_key(w, k)?;
    w.actor_mut(k).ok()?.invisible = hidden;
    on_actor_visibility_change(w, k);
    Some(k)
}

struct Wave {
    s: ActorKey,
    d: ActorKey,
    body: ActorKey,
    arg: SkillArg,
    lv: u8,
    count: i32,
    count_max: i32,
    factor: f32,
}

/// While `count <= count_max` (intentional: one shot more than `count_max`), when the target is within
/// `{550,650,750,850,950}[lv-1]` of the body: a visible projectile (speed 1000) at the body `± rnd(-200, 200)` flies
/// to the target and is deleted 800 ms later; the target's AI path is interrupted; `calc_damage_1(false, Def,
/// Neutral, factor)` is caused and shown; the skill packet comes from the projectile, effect 4353 on the target.
/// Then the body is deleted.
/// RNG: per shot in range `rnd(-200, 200)` x → `rnd(-200, 200)` y → the `calc_damage_1` draws.
fn tick(w: &mut World, st: &mut Wave, me: TaskId) -> HResult {
    // a dead or removed target ends the wave, so it never keeps firing at nothing
    if st.count > st.count_max || w.resolve(st.d).is_none_or(|a| a.actor.hp == 0) {
        ground::remove(w, st.body);
        w.deactivate_task(me);
        return Ok(());
    }
    // a level above 5 is not in the table; it uses the lv 5 range
    let range = RANGE[usize::from(st.lv.clamp(1, 5)) - 1];
    if distance(w, st.body, st.d) <= range {
        shoot(w, st);
    }
    st.count += 1;
    Ok(())
}

fn shoot(w: &mut World, st: &mut Wave) {
    let (Some(skill), Some((map_id, bx, by)), Some((_, tx, ty))) =
        (st.arg.skill.clone(), pos(w, st.body), pos(w, st.d))
    else {
        return;
    };
    let vx = w.rnd(-200, 200); // x offset
    let vy = w.rnd(-200, 200); // y offset
    let Some(proj) = spawn(w, skill, st.body, map_id, bx.wrapping_add(cast_i16(vx)), by.wrapping_add(cast_i16(vy)), false)
    else {
        return;
    };
    Ticker::new("ActivatorC", proj, expire).start(w, 800, 0);
    move_actor(w, MoveKind::Start, proj, [tx, ty, 0], 0, 1000, true, MoveType::BATTLE_MOTION);
    // mob, pet and shadow targets have their AI path interrupted through their own handler, so none of them can
    // stall the task; a partner target is not interrupted.
    if w.resolve(st.d)
        .is_some_and(|a| matches!(a.actor.actor_type(), ActorType::Mob | ActorType::Pet | ActorType::Shadow))
    {
        path_interrupt(w, st.d);
    }
    st.arg.affected_actors.clear();
    let dmg = calc_damage_1(w, false, st.s, st.d, Some(&mut st.arg), DefType::Def, Element::Neutral, 0, st.factor, 0.0);
    cause_damage(w, st.s, st.d, dmg, false);
    show_vessel(w, st.d, dmg, 0, 0, AttackResult::Hit);
    ground::send_skill(w, proj, &st.arg, true);
    send_effect(w, st.d, 4353);
}

/// The projectile ticker has no repeat, so its first call (800 ms) deactivates it and deletes the projectile.
fn expire(w: &mut World, proj: &mut ActorKey, me: TaskId) -> HResult {
    w.deactivate_task(me);
    ground::remove(w, *proj);
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    fn hidden(fx: &SkillFixture) -> usize {
        placed(fx).iter().filter(|&&k| fx.t.w.actor(k).is_ok_and(|a| a.invisible)).count()
    }

    /// lv 1 PC→mob: body offset (+2, -3) hidden; due 100 → first shot: a visible projectile and one hit; the
    /// projectile is gone 800 ms later.
    #[tokio::test(start_paused = true)]
    async fn shock_wave_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([2, -3]);
        assert_eq!(cast(&mut fx, 3418, 1, pc, mob), 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "ActivatorA".into(), due: 100 }]);
        assert_eq!(fx.rng_args(), [(-5, 5), (-5, 5)]);
        let [b] = placed(&fx)[..] else { panic!("one body") };
        assert_eq!(fx.t.w.actor(b).map(|a| (a.x, a.y, a.invisible)).ok(), Some((10052, 10047, true)));
        fx.t.w.rng_test.strict = false;
        fx.t.advance(100).await;
        assert_eq!(placed(&fx).len(), 2);
        assert_eq!(hidden(&fx), 1);
        assert!(fx.trace().contains(&Tr::Task { name: "ActivatorC".into(), due: 800 }));
        assert_eq!(fx.t.w.rng_test.args()[2..4], [(-200, 200), (-200, 200)]);
        fx.t.advance(800).await;
        // the second shot (1100 ms) has not fired yet; the first projectile expired
        assert_eq!(placed(&fx).len(), 1);
    }

    /// `count <= count_max`: lv 1 fires 5 shots (100 .. 4100 ms), the body goes at 5100 ms.
    #[tokio::test(start_paused = true)]
    async fn shock_wave_lv1_fires_count_max_plus_one() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.hp, a.max_hp) = (1_000_000, 1_000_000);
        }
        fx.t.w.rng_test.strict = false;
        cast(&mut fx, 3418, 1, pc, mob);
        fx.trace();
        fx.t.advance(5099).await;
        let shots = fx.trace().iter().filter(|t| matches!(t, Tr::Task { name, .. } if name == "ActivatorC")).count();
        assert_eq!(shots, 5);
        assert_eq!(hidden(&fx), 1);
        fx.t.advance(1).await;
        assert!(placed(&fx).is_empty());
    }

    /// A dead target ends the wave at the next tick and deletes the body.
    #[tokio::test(start_paused = true)]
    async fn shock_wave_stops_on_dead_target() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.rng_test.strict = false;
        cast(&mut fx, 3418, 5, pc, mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.hp = 0;
        }
        fx.trace();
        fx.t.advance(100).await;
        assert!(fx.trace().iter().all(|t| !matches!(t, Tr::Task { .. })));
        assert!(placed(&fx).is_empty());
    }

    /// A mob caster fires like a PC.
    #[tokio::test(start_paused = true)]
    async fn shock_wave_mob_caster() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.hp, a.max_hp) = (1_000_000, 1_000_000);
        }
        fx.t.w.rng_test.strict = false;
        run(&mut fx, 3418, 1, mob, pc);
        fx.t.advance(100).await;
        assert!(fx.trace().contains(&Tr::Task { name: "ActivatorC".into(), due: 800 }));
    }
}
