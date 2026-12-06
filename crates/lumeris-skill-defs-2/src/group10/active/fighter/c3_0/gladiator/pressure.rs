//! Gladiator skill Pressure: an aura that follows the target and slows everything around it.
//! Registered ids: 3391.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16_f32;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, default_buff, ground};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const COUNTS: [u32; 6] = [0, 30, 30, 30, 40, 45];
const VALUE: [f32; 6] = [0.0, 0.03, 0.06, 0.09, 0.12, 0.15];
const SPEEDLESS: [f32; 6] = [0.0, 180.0, 210.0, 240.0, 270.0, 300.0];

struct Aura {
    caster: ActorKey,
    d: ActorKey,
    placed: ActorKey,
    arg: SkillArg,
    count: u32,
    max: u32,
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places an actor at the caster; due 1000, period 1000, `max = COUNTS[lv]` ticks that follow `d`. RNG: none here
/// (see [`tick`]).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level outside the table places nothing
    let Some(&max) = COUNTS.get(usize::from(lv)) else { return };
    let Some(skill) = arg.skill.clone() else { return };
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(placed) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Aura { caster: s, d, placed, arg: arg.partial_clone(), count: 0, max };
    Ticker::new("Pressure", st, tick).start(w, 1000, 1000);
}

/// While `count < max`: every valid target of a 200-unit area around `d` gets "Pressure" for 5000 ms; then a
/// `magic_attack_6` with no targets, the SKILL event, `count += 1`. The tick after the last one removes the placed
/// actor. RNG: none.
// intentional: a `d` that is gone or invisible leaves an empty target set, and the aura keeps ticking to its count.
fn tick(w: &mut World, st: &mut Aura, me: TaskId) -> HResult {
    if st.count >= st.max {
        w.deactivate_task(me);
        ground::remove(w, st.placed);
        return Ok(());
    }
    let aura_map = w.resolve(st.placed).map(|a| a.actor.map_id);
    let d = w.resolve(st.d).filter(|a| !a.actor.invisible).map(|a| (a.actor.map_id, a.actor.x, a.actor.y));
    let actors = match (d, aura_map) {
        (Some((m, ..)), Some(am)) if m == am => area::area(w, st.d, 200, true),
        // `d` left the aura's map: the area is taken on the aura's map at `d`'s x/y
        (Some((_, x, y)), Some(am)) => area::area_xy(w, am, x, y, 200, true),
        _ => Vec::new(),
    };
    st.arg.affected_actors.clear();
    for i in actors {
        if check_valid_attack_target(w, st.caster, i) {
            let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
            additions::apply(w, i, default_buff(st.arg.skill.clone(), "Pressure", 5000, 5000, beh));
        }
    }
    magic_attack_6(w, st.caster, &[], &mut st.arg, Element::Neutral, 0.0);
    ground::send_skill(w, st.placed, &st.arg, false);
    st.count += 1;
    Ok(())
}

/// Lowers aspd and cspd by `VALUE[level]` of their base and speed by `SPEEDLESS[level]` (all stored), sets the flag,
/// BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = lv_index(c);
    // a level outside the tables lowers nothing
    let (Some(&v), Some(&sp)) = (VALUE.get(l), SPEEDLESS.get(l)) else { return };
    let Ok(x) = w.actor(a) else { return };
    let aspd = i32::from(cast_i16_f32(f32::from(x.status.aspd) * v));
    let cspd = i32::from(cast_i16_f32(f32::from(x.status.cspd) * v));
    let speed = i32::from(cast_i16_f32(sp));
    c.set_var("PRESSURE_ASPD", aspd);
    c.set_var("PRESSURE_CSPD", cspd);
    c.set_var("PRESSURE_SPEED", speed);
    add(w, a, |s| &mut s.aspd_skill, aspd.wrapping_neg());
    add(w, a, |s| &mut s.cspd_skill, cspd.wrapping_neg());
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_sub(speed);
    }
    flag(w, a, BuffFlag::SpeedDown, true);
    bc(w, a, true);
}

/// Restores the stored aspd, cspd and speed, clears the flag, BC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.aspd_skill, c.var("PRESSURE_ASPD"));
    add(w, a, |s| &mut s.cspd_skill, c.var("PRESSURE_CSPD"));
    let speed = c.var("PRESSURE_SPEED");
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_add(speed);
    }
    flag(w, a, BuffFlag::SpeedDown, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::run;

    /// lv 1 centred on the PC: each second the mob (aspd 100) gets Pressure (aspd -3, speed -180); 30 ticks, then
    /// the aura is deleted on the 31st.
    #[tokio::test(start_paused = true)]
    async fn pressure_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.aspd = 100;
        }
        run(&mut fx, 3391, 1, pc, pc);
        assert!(matches!(fx.trace().last(), Some(Tr::Task { due: 1000, .. })));
        fx.t.advance(1000).await;
        assert!(fx.trace().contains(&Tr::Apply { name: "Pressure".into(), target: mob, life: 5000 }));
        let st = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.aspd_skill, a.status.speed_skill));
        assert_eq!(st(&fx), Ok((-3, -180)));
        fx.t.advance(29_000).await;
        let applies = fx.trace().iter().filter(|t| matches!(t, Tr::Apply { name, .. } if name == "Pressure")).count();
        assert_eq!(applies, 29);
        fx.t.advance(1000).await;
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Apply { .. })), "the 31st tick only deletes");
        fx.t.advance(5000).await;
        assert_eq!(st(&fx), Ok((0, 0)));
        assert!(fx.rng_args().is_empty());
    }

    /// With `d` gone the target sets are empty, and the aura still runs its 30 ticks.
    #[tokio::test(start_paused = true)]
    async fn pressure_keeps_ticking_without_d() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3391, 1, pc, pc);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.invisible = true;
        }
        fx.trace();
        fx.t.advance(30_000).await;
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Apply { target, .. } if *target == mob)));
    }
}
