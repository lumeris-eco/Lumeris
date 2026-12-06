//! Maestro skill Waste Throwing: a placed junk pile that hits the enemies on it and may stun, slow, silence, root or
//! confuse them.
//! Registered ids: 2550.

use lumeris_db::item::EquipSlot;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::right_hand2;
use crate::group07::active::backpackers::c3_0::harvest::twine::is_boss;

/// A PC needs an item in the right hand or in RIGHT_HAND2; other casters pass. Charge Strike uses the same check.
pub(crate) fn check_possible(w: &World, s: ActorKey) -> bool {
    match w.pc(s) {
        Ok(p) => p.inventory.equipment(EquipSlot::RightHand).is_some() || right_hand2(w, s),
        Err(_) => true,
    }
}

/// -5 without a weapon, -17 when a placed skill is within 200 of the target.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if !check_possible(w, s) {
        return -5;
    }
    let (Some(map_id), Some((x, y))) = (w.resolve(s).map(|a| a.actor.map_id), d.and_then(|d| w.resolve(d)).map(|a| (a.actor.x, a.actor.y)))
    else {
        return 0;
    };
    if check_actor_skill_in_range(w, map_id, x, y, 200) { -17 } else { 0 }
}

struct St {
    caster: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    factor: f32,
    lifetime: i32,
    count: i32,
    count_max: i32,
}

/// The `factor` bonus of the right-hand refine level: 1..=4 → 1.2, 5..=10 → 1.25, 11..=24 → 1.35, 25..=29 → 1.55,
/// 30 → 1.8, anything else (0 included) adds nothing.
fn refine_bonus(refine: u16) -> f32 {
    let mut f = 0.0f32;
    if (1..=4).contains(&refine) {
        f += 1.2;
    }
    if (5..=10).contains(&refine) {
        f += 1.25;
    } else if (11..=24).contains(&refine) {
        f += 1.35;
    } else if (25..=29).contains(&refine) {
        f += 1.55;
    } else if refine == 30 {
        f += 1.8;
    }
    f
}

/// Places a skill actor at `d` that ticks every `800*lv / count_max` ms, starting at 0.
/// RNG: per tick, per valid target within 200 of the placement: the stun, slow, silence, cannot-move and confuse
/// rolls (`rnd(0, 99)` each, in that order) → [physical attack draws].
// a caster without a right-hand item, or a non-PC caster, uses refine 0
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some((map_id, x, y)), Some(skill)) = (w.resolve(d).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)), arg.skill.clone()) else {
        return;
    };
    // intentional: a level past the table ends the skill here, before anything is placed
    let Some(&count_max) = [0, 6, 8, 10, 12, 16].get(usize::from(lv)) else { return };
    // security: lv 0 gives `count_max` 0; stop before placing anything, so the tick period never divides by zero
    if count_max == 0 {
        return;
    }
    let Some(actor) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let refine = w.pc(s).ok().and_then(|p| p.inventory.equipment(EquipSlot::RightHand)).map_or(0, |it| it.refine);
    let factor = 0.3f32 + 0.1f32 * f32::from(lv) + refine_bonus(refine);
    let lifetime = 800 * i32::from(lv);
    let st = St { caster: s, actor, arg: arg.partial_clone(), factor, lifetime, count: 0, count_max };
    Ticker::new("WasteThrowing", st, tick).start(w, 0, lifetime / count_max);
}

/// `count_max` ticks of status rolls and a physical attack, then the placement is removed.
fn tick(w: &mut World, st: &mut St, me: TaskId) -> HResult {
    if st.count >= st.count_max {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    let actors = area::area(w, st.actor, 200, false);
    st.arg.affected_actors.clear();
    let skill = st.arg.skill.clone();
    let life = st.lifetime;
    let mut affected = Vec::new();
    for i in actors {
        if !check_valid_attack_target(w, st.caster, i) || i == st.caster {
            continue;
        }
        // stun roll
        if can_addition_apply_default(w, st.caster, i, DefaultAdditions::Stun, 30) && !is_boss(w, i) {
            let b = concrete::stun(w, skill.clone(), i, life);
            additions::apply(w, i, b);
        }
        // slow roll
        if can_addition_apply_default(w, st.caster, i, DefaultAdditions::SlowFoot, 30) && !is_boss(w, i) {
            let b = concrete::move_speed_down(w, skill.clone(), i, life);
            additions::apply(w, i, b);
        }
        // silence roll
        if can_addition_apply_default(w, st.caster, i, DefaultAdditions::Silence, 30) && !is_boss(w, i) {
            let b = concrete::silence(w, skill.clone(), i, life);
            additions::apply(w, i, b);
        }
        // cannot-move roll
        if can_addition_apply_default(w, st.caster, i, DefaultAdditions::CannotMove, 30) && !is_boss(w, i) {
            additions::apply(w, i, concrete::cannot_move(skill.clone(), life));
        }
        // confuse roll
        if can_addition_apply_default(w, st.caster, i, DefaultAdditions::Confuse, 30) && !is_boss(w, i) {
            let b = concrete::confuse(w, skill.clone(), i, life);
            additions::apply(w, i, b);
        }
        affected.push(i);
    }
    let element = w.resolve(st.caster).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, st.caster, &affected, &mut st.arg, element, st.factor);
    ground::send_skill(w, st.actor, &st.arg, false);
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{arg_lv, entry, phys};

    #[test]
    fn waste_throwing_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2550), fx.pc, fx.mob, 1), -5);
    }

    /// security: lv 0 (`count_max` 0) neither panics nor places anything.
    #[test]
    fn waste_throwing_lv0_is_a_no_op() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = arg_lv(&fx, 2550, 1, pc, mob);
        let before = fx.t.w.actors.len();
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 0));
        assert!(fx.trace().is_empty());
        assert_eq!(fx.t.w.actors.len(), before);
    }

    #[test]
    fn waste_throwing_refine_table() {
        let got: Vec<f32> = [0, 1, 4, 5, 10, 11, 24, 25, 29, 30].into_iter().map(refine_bonus).collect();
        assert_eq!(got, [0.0, 1.2, 1.2, 1.25, 1.25, 1.35, 1.35, 1.55, 1.55, 1.8]);
    }

    /// A PC without a right-hand item casts with refine 0: lv 1, period 133, six ticks of five failed status rolls
    /// plus a physical attack k 0.4 on the mob, then the placement is removed.
    #[tokio::test(start_paused = true)]
    async fn waste_throwing_lv1_trace_without_right_hand() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = arg_lv(&fx, 2550, 1, pc, mob);
        let before = fx.t.w.actors.len();
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Task { name: "WasteThrowing".into(), due: 0 }]);
        assert_eq!(fx.t.w.actors.len(), before + 1);
        fx.t.w.rng_test.strict = false;
        for t in [0, 133, 133, 133, 133, 133] {
            fx.script([99, 99, 99, 99, 99, 6, 10, 40, 17, 0, 6000]);
            fx.t.advance(t).await;
        }
        let tr = fx.trace();
        assert_eq!(tr.iter().filter(|t| **t == phys(1, 0.4, 2)).count(), 6, "{tr:?}");
        fx.t.advance(133).await;
        assert_eq!(fx.t.w.actors.len(), before);
    }
}
