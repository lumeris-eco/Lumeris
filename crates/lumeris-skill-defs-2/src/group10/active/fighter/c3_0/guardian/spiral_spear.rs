//! Guardian skill 2513: Spiral Spear, a field at the target that hits the actors around it several times.
//! Registered ids: 2513.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;

const RANGE: [i16; 6] = [150, 150, 150, 250, 150, 250];
const COUNTS: [u32; 6] = [0, 4, 4, 5, 7, 12];

struct Spear {
    caster: ActorKey,
    placed: ActorKey,
    arg: SkillArg,
    factor: f32,
    range: i16,
    count: u32,
    max: u32,
}

/// -17 when a non-stackable skill actor is already within `RANGE[lv]` of `d`.
// intentional: any heal or music field in range makes `check_actor_skill_in_range` report nothing, so no -17
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let l = usize::from(arg.skill.as_ref().map_or(0, |k| k.level));
    // a level above 5 is past the table and is refused
    let Some(&range) = RANGE.get(l) else { return -17 };
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return 0 };
    let Some((x, y)) = d.and_then(|d| w.resolve(d)).map(|a| (a.actor.x, a.actor.y)) else { return 0 };
    if check_actor_skill_in_range(w, map_id, x, y, range) { -17 } else { 0 }
}

/// Places a field actor at `d`: due 0, `period = 2500 / COUNTS[lv]` ms, `COUNTS[lv]` ticks,
/// `factor = 1.3 + 0.2 * lv`. RNG: none here (see [`tick`]).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let l = usize::from(lv);
    // level 0 (zero ticks) and a level above 5 place nothing
    let (Some(&max), Some(&range)) = (COUNTS.get(l), RANGE.get(l)) else { return };
    if max == 0 {
        return;
    }
    let Some(skill) = arg.skill.clone() else { return };
    let Some((map_id, x, y)) = w.resolve(d).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(placed) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let factor = 1.3f32 + 0.2f32 * f32::from(lv);
    let period = 2500 / i32::try_from(max).unwrap_or(1);
    let st = Spear { caster: s, placed, arg: arg.partial_clone(), factor, range, count: 0, max };
    Ticker::new("SpiralSpear", st, tick).start(w, 0, period);
}

/// One physical attack on the valid targets of `area::targets(placed, range)`, the SKILL event, `count += 1`; the
/// tick after the last removes the field. RNG: [`physical_attack_2` draws] per target.
fn tick(w: &mut World, st: &mut Spear, me: TaskId) -> HResult {
    if st.count >= st.max {
        w.deactivate_task(me);
        ground::remove(w, st.placed);
        return Ok(());
    }
    let list = area::targets(w, st.caster, st.placed, st.range, false);
    st.arg.affected_actors.clear();
    let e = weapon_element(w, st.caster);
    physical_attack_2(w, st.caster, &list, &mut st.arg, e, st.factor);
    ground::send_skill(w, st.placed, &st.arg, false);
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, cast, run};

    /// lv 1: 4 hits on the mob at 0/625/1250/1875 ms (k 1.5), then the field is deleted.
    #[tokio::test(start_paused = true)]
    async fn spiral_spear_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS.repeat(4));
        run(&mut fx, 2513, 1, pc, mob);
        fx.t.advance(0).await;
        fx.t.advance(1).await;
        fx.t.advance(1875).await;
        let n = fx.trace().iter().filter(|t| matches!(t, Tr::Phys { atk_bonus, .. } if *atk_bonus == 1.5)).count();
        assert_eq!(n, 4);
        fx.t.advance(625).await;
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Phys { .. })));
        fx.rng_args();
    }

    /// The tick arg is a `partial_clone` that resets the attack type: a cast arg carrying STAB (atk3) still ticks
    /// with BLOW, the atk1 draw.
    #[tokio::test(start_paused = true)]
    async fn spiral_spear_tick_arg_is_partial_clone() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.min_atk1, a.status.max_atk1, a.status.min_atk3, a.status.max_atk3) = (11, 11, 333, 333);
        }
        fx.script(PHYS.map(|v| if v == 0 { 11 } else { v }));
        let mut arg = crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::with_level(&fx, 2513, 1, pc, mob);
        arg.attack_type = 2;
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 1));
        fx.t.advance(0).await;
        let args = fx.rng_args();
        assert!(args.contains(&(11, 11)) && !args.contains(&(333, 333)), "{args:?}");
    }

    /// The -17 check: a running SpiralSpear field at the mob blocks a second cast there.
    #[tokio::test(start_paused = true)]
    async fn spiral_spear_try_cast_blocked_by_field() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.x = 30000;
        }
        let (mx, my) = (30000, fx.t.w.actor(mob).map(|a| a.y).expect("mob"));
        let skill = lumeris_db::skill::Skill { level: 1, ..Default::default() };
        let map_id = fx.t.w.actor(pc).map(|a| a.map_id).expect("pc");
        let placed = ground::place(&mut fx.t.w, skill, pc, map_id, mx, my, HandlerKind::Null, 0);
        assert!(placed.is_some());
        assert_eq!(cast(&mut fx, 2513, 1, pc, mob), -17);
    }

    /// A heal field (2536) in range hides the other field: no -17.
    #[test]
    fn spiral_spear_heal_field_disables_check() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        let (mx, my, map_id) = fx.t.w.actor(mob).map(|a| (a.x, a.y, a.map_id)).expect("mob");
        let plain = lumeris_db::skill::Skill { level: 1, ..Default::default() };
        let heal_data = lumeris_db::skill::SkillData { id: 2536, ..Default::default() };
        let heal = lumeris_db::skill::Skill { data: std::sync::Arc::new(heal_data), level: 1, ..Default::default() };
        ground::place(&mut fx.t.w, plain, pc, map_id, mx, my, HandlerKind::Null, 0);
        ground::place(&mut fx.t.w, heal, pc, map_id, mx, my, HandlerKind::Null, 0);
        assert_eq!(cast(&mut fx, 2513, 1, pc, mob), 0);
    }
}
