//! Event skill 9225: magic reflection buff.
//! Registered ids: 9225.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the 120 s "MagicReflect" buff on `d` with empty handlers; the reflection itself is read by name in the damage
/// code. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, d, default_buff(arg.skill.clone(), "MagicReflect", 120000, 120000, FnBehavior::default()));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[test]
    fn a_reflection_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 9225).expect("9225 registered");
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(e, pc, mob, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MagicReflect".into(), target: mob, life: 120000 }]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("9225");
    }
}
