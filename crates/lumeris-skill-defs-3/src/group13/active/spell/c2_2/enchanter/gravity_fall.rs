//! Gravity Fall: earth magic around the cast cell that may also slow each target.
//! Registered ids: 3318, 7650.

use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// Mob use is always level 5. Each valid attack target within 250 of the cast cell rolls `SlowFoot` at
/// 20 + 6 * lv against the cast target `d`; on success it gets `move_speed_down` for (4 + 2 * lv) * 1000 ms. Every
/// valid target is listed and then takes earth magic, factor 2.5 + 0.8 * lv. Random draws: one `(0, 99)` roll per
/// target (none when `d` resists fully or is a boss), then those of `magic_attack_6`.
// intentional: the slow roll reads the cast target, not the area target
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 5 } else { lv };
    let factor = 2.5f32 + 0.8f32 * f32::from(lv);
    let rate = 20 + i32::from(lv) * 6;
    let slow = (4 + i32::from(lv) * 2) * 1000;
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let mut list = Vec::new();
    // the area around the cast cell includes invisible actors
    for act in area::area_xy(w, map_id, x, y, 250, true) {
        if !check_valid_attack_target(w, s, act) {
            continue;
        }
        // when the cast target is gone, the area target rolls instead
        let roll = if w.resolve(d).is_some() { d } else { act };
        if can_addition_apply_default(w, s, roll, DefaultAdditions::SlowFoot, rate) {
            let b = move_speed_down(w, arg.skill.clone(), act, slow);
            additions::apply(w, act, b);
        }
        list.push(act);
    }
    magic_attack_6(w, s, &list, arg, Element::Earth, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 1 at the PC's cell on the mob: slow roll 25 hits (rate 26) → 6000 ms, then one Earth hit (k 3.3).
    #[test]
    fn gravity_fall_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([25, MAG[0], MAG[1]]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast_at_pc(&mut fx, 3318, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args(), [(0, 99), (0, 0), (0, 6000)]);
        let tr = fx.trace();
        assert!(tr.contains(&apply("MoveSpeedDown", mob, 6000)));
        assert!(tr.contains(&magic(1, Element::Earth, 2.5f32 + 0.8f32 * 1.0)));
        fx.check_clean("3318");
    }

    /// 7650 (mob use) is level 5 whatever the cast level: slow 14000, k 6.5.
    #[test]
    fn gravity_fall_mob_use_level_5() {
        let mut fx = SkillFixture::new();
        fx.script([0, MAG[0], MAG[1]]);
        let (pc, mob) = (fx.pc, fx.mob);
        let e = entry(7650);
        let mut a = arg(&fx, 7650, 1, pc, mob);
        (a.x, a.y) = PC_CELL;
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut a, 1));
        let tr = fx.trace();
        assert!(tr.contains(&apply("MoveSpeedDown", mob, 14000)));
        assert!(tr.contains(&magic(1, Element::Earth, 2.5f32 + 0.8f32 * 5.0)));
    }

    /// A gone cast target lets the area target roll.
    #[test]
    fn gravity_fall_gone_target_uses_act() {
        let mut fx = SkillFixture::new();
        fx.script([0, MAG[0], MAG[1]]);
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        lumeris_skill::kit::ground::remove(&mut fx.t.w, partner);
        let e = entry(3318);
        let mut a = arg(&fx, 3318, 1, pc, partner);
        (a.x, a.y) = PC_CELL;
        fx.t.step(|w| (e.proc)(w, pc, partner, &mut a, 1));
        assert_eq!(fx.rng_args(), [(0, 99), (0, 0), (0, 6000)]);
        assert!(additions::has(&fx.t.w, mob, "MoveSpeedDown"));
    }
}
