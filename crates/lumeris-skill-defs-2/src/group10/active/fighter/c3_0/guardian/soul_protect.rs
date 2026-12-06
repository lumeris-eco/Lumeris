//! Guardian skill 3386: Soul Protect, a marker buff checked by the forced end of a possession.
//! Registered ids: 3386.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the default buff "SoulProtect" on the caster for `(15 + 20 * lv) * 1000` ms with no handlers; the forced
/// end of a possession checks the name. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = (15 + 20 * i32::from(lv)) * 1000;
    additions::apply(w, s, default_buff(arg.skill.clone(), "SoulProtect", life, life, FnBehavior::default()));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::cast;

    #[test]
    fn soul_protect_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3386, 1, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SoulProtect".into(), target: pc, life: 35000 }]);
        assert!(fx.rng_args().is_empty());
    }
}
