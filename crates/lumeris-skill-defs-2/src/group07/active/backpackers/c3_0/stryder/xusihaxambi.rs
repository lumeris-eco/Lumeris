//! Stryder skill Xusihaxambi: a whirl of rope hits around the caster that may stun.
//! Registered ids: 2482.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target, is_equipment_right};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::right_hand2;

/// A PC needs a right-hand item, and that item must be a ROPE or there must also be an item in RIGHT_HAND2; other
/// casters pass.
fn check_possible(w: &World, s: ActorKey) -> bool {
    match w.pc(s) {
        Ok(p) => p.inventory.equipment(EquipSlot::RightHand).is_some() && (is_equipment_right(w, s, &[ItemType::ROPE]) || right_hand2(w, s)),
        Err(_) => true,
    }
}

/// -5 unless `check_possible`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if check_possible(w, s) { 0 } else { -5 }
}

struct St {
    caster: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    factor: f32,
    lv: u8,
    count: i32,
}

/// Places a skill actor at the caster's position (on the map of `d`) that ticks every 100 ms, starting at 0: 8 hits
/// of `1.75+0.25*lv`.
/// RNG: per tick, per valid target within 200 of the caster (the caster included in the scan): the stun roll
/// `rnd(0, 99)` → [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some((x, y)), Some(map_id), Some(skill)) =
        (w.resolve(s).map(|a| (a.actor.x, a.actor.y)), w.resolve(d).map(|a| a.actor.map_id), arg.skill.clone())
    else {
        return;
    };
    let level = skill.level;
    let Some(actor) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = St { caster: s, actor, arg: arg.partial_clone(), factor: 1.75f32 + 0.25f32 * f32::from(lv), lv: level, count: 0 };
    Ticker::new("Xusihaxambi", st, tick).start(w, 0, 100);
}

/// Eight ticks of stun rolls and a physical attack, then the placement is removed.
// intentional (client-visible): the argument's affected-actor list is never cleared, so an empty tick broadcasts
// the previous results again
fn tick(w: &mut World, st: &mut St, me: TaskId) -> HResult {
    if st.count >= 8 {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    let lv = i32::from(st.lv);
    let mut affected = Vec::new();
    for i in area::area(w, st.caster, 200, true) {
        if !check_valid_attack_target(w, st.caster, i) {
            continue;
        }
        // stun roll
        if can_addition_apply_default(w, st.caster, i, DefaultAdditions::Stun, 10 * lv) {
            let b = stun(w, None, i, 6000 - 1000 * lv);
            // the stun goes into the target's own addition table, so the caster never keeps a stale "Stun" that would
            // lock it up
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
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{arg_lv, phys, tc};

    #[test]
    fn xusihaxambi_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 2482, 1, pc, pc), -5);
    }

    /// lv 1: the first tick's stun roll passes (`rnd(0, 99)` = 0) and the stun lands on the mob, not in the caster's
    /// table; eight ticks of physical attack k 2.0, then the placement is removed.
    #[tokio::test(start_paused = true)]
    async fn xusihaxambi_lv1_stun_on_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = arg_lv(&fx, 2482, 1, pc, pc);
        let before = fx.t.w.actors.len();
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Task { name: "Xusihaxambi".into(), due: 0 }]);
        fx.t.w.rng_test.strict = false;
        fx.script([0]);
        fx.t.w.rng_test.strict = false;
        fx.t.advance(0).await;
        assert!(additions::has(&fx.t.w, mob, "Stun"), "stun on the target");
        assert!(!additions::has(&fx.t.w, pc, "Stun"), "no stale stun on the caster");
        for _ in 0..7 {
            fx.script([99]);
            fx.t.w.rng_test.strict = false;
            fx.t.advance(100).await;
        }
        let tr = fx.trace();
        assert_eq!(tr.iter().filter(|t| **t == phys(1, 2.0, 2)).count(), 8, "{tr:?}");
        fx.t.advance(100).await;
        assert_eq!(fx.t.w.actors.len(), before);
    }
}
