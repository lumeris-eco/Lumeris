//! Alchemist skill 954: Food Throw, a passive marker with no effect of its own.

use crate::group15::passive::advance_novice::joker::full_weapon_master::passive;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the passive `"FoodThrow"` with no handlers; nothing reads it. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, s, arg, "FoodThrow", None, None);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    #[test]
    fn food_throw_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 954, 1, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "FoodThrow".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(additions::has(&fx.t.w, pc, "FoodThrow"));
        fx.check_clean("954");
    }
}
