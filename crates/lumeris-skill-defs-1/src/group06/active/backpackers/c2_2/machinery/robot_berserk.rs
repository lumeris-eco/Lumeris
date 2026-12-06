//! Machinery skill: robot berserk.
//! Registered ids: 2322.

use lumeris_map_core::combat::additions::{self, concrete::berserk};
use lumeris_skill::prelude::*;

/// Always -54: the skill can never be cast directly.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    -54
}

/// `berserk` on the caster for `10000 * lv` ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let b = berserk(arg.skill.clone(), 10000 * i32::from(lv));
    additions::apply(w, s, b);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    #[test]
    fn robot_berserk_proc_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, e) = (fx.pc, entry(2322));
        let mut arg = fx.arg(2322, 2, pc, pc);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 2));
        assert_eq!(fx.trace(), [Tr::Apply { name: "Berserk".into(), target: pc, life: 20000 }]);
        assert!(fx.rng_args().is_empty());
    }

    #[test]
    fn robot_berserk_try_cast_sealed() {
        let mut fx = SkillFixture::new();
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        fx.script([]);
        assert_eq!(fx.cast(entry(2322), fx.pc, fx.pc, 1), -54);
    }
}
