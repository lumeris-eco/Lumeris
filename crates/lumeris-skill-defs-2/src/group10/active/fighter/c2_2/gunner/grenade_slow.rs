//! Gunner skill Grenade Slow: a ground grenade that may slow every valid target in the blast.
//! Registered ids: 2291.

use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::grenade_shot::grenade_try_cast;

/// Requires a valid attack target `d` and the grenade weapon check, else -5; no grenade -2.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if !d.is_some_and(|d| check_valid_attack_target(w, s, d)) {
        return -5;
    }
    grenade_try_cast(w, s)
}

/// `arg_type = Attack`; every valid target of a 100-unit area around the ground cell gets a `SlowFoot` addition roll
/// at `20+10·lv` → `move_speed_down` for 6000 ms. No damage. RNG: one `rnd(0, 99)` per target.
// intentional: the roll checks the `SlowFoot` resistance while the applied debuff is `move_speed_down`; the grenade
// is never consumed.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 20 + 10 * i32::from(lv);
    arg.arg_type = SkillArgType::Attack;
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    for i in area::targets_xy(w, s, x, y, 100) {
        // one draw per target
        if can_addition_apply_default(w, s, i, DefaultAdditions::SlowFoot, rate) {
            let b = move_speed_down(w, arg.skill.clone(), i, 6000);
            additions::apply(w, i, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, with_level};

    #[test]
    fn grenade_slow_try_cast_checks_target_then_gun() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2291, 1, pc, pc), -5);
        assert_eq!(cast(&mut fx, 2291, 1, pc, mob), -5);
    }

    /// lv 1 on the mob's cell: rate 30, draw 29 applies a 6000 ms `move_speed_down`.
    #[test]
    fn grenade_slow_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([29]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = with_level(&fx, 2291, 1, pc, mob);
        arg.x = pos_x16to8(MOB_POS.0, 256);
        arg.y = pos_y16to8(MOB_POS.1, 256);
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 1));
        let tr = fx.trace();
        assert_eq!(tr.last(), Some(&Tr::Apply { name: "MoveSpeedDown".into(), target: mob, life: 6000 }));
        assert_eq!(fx.rng_args(), [(0, 99)]);
    }
}
