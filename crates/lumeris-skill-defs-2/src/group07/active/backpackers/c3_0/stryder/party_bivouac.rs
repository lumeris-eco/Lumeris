//! Stryder skill Party Bivouac: an HP recovery camp.
//! Registered ids: 3402.

use lumeris_map_core::combat::additions::{self, concrete::hp_recovery};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For **each** actor within 300 of the caster (the caster included): HP recovery (300000 ms, period 5000 ms) on the
/// **caster**. RNG: none.
// intentional: the recovery always lands on the caster, so N actors give N starts and N-1 ends (packets in call order)
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for _ in area::area(w, s, 300, true) {
        additions::apply(w, s, hp_recovery(arg.skill.clone(), 300000, 5000, false));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{run, tc};

    /// Three actors in range (PC, mob, partner) → three HPRecovery applies, all on the caster, which ends up with one.
    #[test]
    fn party_bivouac_applies_once_per_actor_on_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3402, 1, pc, pc), 0);
        run(&mut fx, 3402, 1, pc, pc);
        let tr = fx.trace();
        let n = area::area(&fx.t.w, pc, 300, true).len();
        assert!(n >= 1);
        assert_eq!(tr, vec![Tr::Apply { name: "HPRecovery".into(), target: pc, life: 300000 }; n]);
        assert!(additions::has(&fx.t.w, pc, "HPRecovery"));
        fx.check_clean("3402");
    }
}
