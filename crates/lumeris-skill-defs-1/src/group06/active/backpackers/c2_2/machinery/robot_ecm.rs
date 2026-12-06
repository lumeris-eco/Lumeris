//! Machinery skill: robot ECM (confuses nearby enemies).
//! Registered ids: 2369.

use lumeris_map_core::combat::additions::{self, concrete::confuse};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_skill::kit::area::area;
use lumeris_skill::prelude::*;

use super::robot_amobm::robot;

/// A robot pet, else -54.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if robot(w, s) { 0 } else { -54 }
}

/// Confuse for `3000 + 500 * lv` ms at rate `20 + 5 * lv` on each valid target within 200.
/// RNG: one `rnd(0, 99)` per valid target (`can_addition_apply_default`).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 20 + 5 * i32::from(lv);
    let lifetime = 3000 + 500 * i32::from(lv);
    for act in area(w, s, 200, false) {
        if check_valid_attack_target(w, s, act) && can_addition_apply_default(w, s, act, DefaultAdditions::Confuse, rate) {
            // the confuse roll passed
            let b = confuse(w, arg.skill.clone(), act, lifetime);
            additions::apply(w, act, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// lv 2: rate 30, roll 29 confuses the fixture mob for 4000 ms; one roll only (the partner is no target).
    #[test]
    fn robot_ecm_lv2_trace() {
        let mut fx = SkillFixture::new();
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        fx.script([29]);
        assert_eq!(fx.cast(entry(2369), fx.pc, fx.pc, 2), 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Confuse".into(), target: fx.mob, life: 4000 }]);
        fx.check_clean("2369");
    }

    #[test]
    fn robot_ecm_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2369), fx.pc, fx.mob, 1), -54);
    }
}
