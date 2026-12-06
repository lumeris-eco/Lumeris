//! Marionette skill 5524: charge that pushes the target back.
//! Registered ids: 5524.

use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `push_back(s, d, 6)`, no damage. RNG: only the same-cell draws of `push_back`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    push_back(w, s, d, 6);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// Adjacent mob: pushed 6 cells, no draw.
    #[test]
    fn m_charge3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 5524, pc, mob, 1);
        assert_eq!(fx.trace(), [Tr::PushBack { n: 6 }]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("5524");
    }
}
