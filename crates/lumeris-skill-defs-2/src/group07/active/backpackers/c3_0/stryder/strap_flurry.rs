//! Stryder skill Strap Flurry: pulls the enemies around the caster in with a rope and hits them.
//! Registered ids: 2490.

use lumeris_db::actor::ActorPc;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{SkillList, check_valid_attack_target, lvmax};
use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::rope_or_right_hand2;


/// Needs a rope or an item in RIGHT_HAND2, else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if rope_or_right_hand2(w, s) { 0 } else { -5 }
}

/// The max level of skill `id` when it is in `list` or among the dual-job skills; `None` otherwise.
fn has_lv(pc: &ActorPc, id: u32, list: SkillList) -> Option<u8> {
    let d = match list {
        SkillList::Skills2_2 => &pc.skills2_2,
        _ => &pc.skills3,
    };
    (d.contains_key(&id) || pc.dual_job_skills.iter().any(|x| x.id() == id)).then(|| lvmax(pc, id, &[list]))
}

/// `f = 1.1+0.3*lv`, plus `1.9 + 0.1 * lv` of skill 2337 and `0.1 * lv` of skill 992 when the PC has them. Each valid
/// attack target within 400 of the caster (the caster included in the scan) is pulled onto the caster (`move_actor`
/// start, speed 20000, `MoveType::BATTLE_MOTION`) before one `physical_attack_2(list, weapon element, f)`.
/// RNG: [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 1.1f32 + 0.3f32 * f32::from(lv);
    if let Ok(pc) = w.pc(s) {
        if let Some(l) = has_lv(pc, 2337, SkillList::Skills2_2) {
            factor += 1.9f32 + 0.1f32 * f32::from(l);
        }
        if let Some(l) = has_lv(pc, 992, SkillList::Skills3) {
            factor += 0.1f32 * f32::from(l);
        }
    }
    let Some((sx, sy)) = w.resolve(s).map(|a| (a.actor.x, a.actor.y)) else { return };
    let mut affected = Vec::new();
    for i in area::area(w, s, 400, true) {
        if check_valid_attack_target(w, s, i) {
            affected.push(i);
            let dir = w.resolve(i).map_or(0, |a| a.actor.dir);
            move_actor(w, MoveKind::Start, i, [sx, sy, 0], dir, 20000, true, MoveType::BATTLE_MOTION);
        }
    }
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &affected, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{phys, phys_draws, run, tc};

    #[test]
    fn strap_flurry_try_cast_no_rope() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 2490, 1, pc, mob), -5);
    }

    /// lv 1: the mob is pulled onto the caster's cell, then one physical attack k 1.4.
    #[test]
    fn strap_flurry_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws());
        let (pc, mob) = (fx.pc, fx.mob);
        // the PC already sees the mob (the fixture mob has no mob data, so a fresh appear packet would fail)
        let mid = fx.t.w.actor(mob).map(|a| a.actor_id).expect("mob");
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.visible_actors.push(mid);
        }
        run(&mut fx, 2490, 1, pc, pc);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys(1, 1.1 + 0.3, 2)]);
        let at = |k| fx.t.w.actor(k).map(|a| (a.x, a.y)).ok();
        assert_eq!(at(mob), at(pc));
        fx.check_clean("2490 lv1");
    }
}
