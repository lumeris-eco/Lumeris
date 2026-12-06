//! Pet skill: area stun around the caster.
//! Registered ids: 2109.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Each valid target within 150 of the caster is stunned for 8 s with chance `20+5*lv` percent.
/// RNG: one `rnd(0, 99)` stun roll per target, in area order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 20 + 5 * i32::from(lv);
    for t in area::targets(w, s, s, 150, false) {
        // stun roll
        if can_addition_apply_default(w, s, t, DefaultAdditions::Stun, rate) {
            let b = stun(w, arg.skill.clone(), t, 8000);
            additions::apply(w, t, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 1: the mob's roll 24 < 25 stuns it for 8 s.
    #[test]
    fn pet_war_cry_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([24]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2109, pc, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Area { r: 150, .. }));
        assert_eq!(t[1..], [Tr::Apply { name: "Stun".into(), target: mob, life: 8000 }]);
    }
}
