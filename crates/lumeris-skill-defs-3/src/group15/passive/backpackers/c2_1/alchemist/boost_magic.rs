//! Alchemist skill 943: Boost Magic, a passive whose level the item-crafting code reads.

use crate::group15::passive::advance_novice::joker::full_weapon_master::passive;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive `"BoostMagic"`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, s, arg, "BoostMagic", Some(start), Some(end));
}

/// Replaces the variable `BoostMagic` with `lv`; item enhancement reads it for materials
/// 90000045/90000055/16004800/10087403.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let l = i32::try_from(lv_index(c)).unwrap_or(0);
    c.vars.retain(|(k, _)| k != "BoostMagic");
    c.set_var("BoostMagic", l);
}

/// Removes the variable `BoostMagic`.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "BoostMagic");
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 5: the passive holds `BoostMagic` at 5.
    #[test]
    fn boost_magic_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 943, 5, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "BoostMagic".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, pc, "BoostMagic", "BoostMagic"), Some(5));
        fx.check_clean("943");
    }

    #[test]
    fn boost_magic_end_removes_the_value() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut c = lumeris_map_core::combat::additions::AdditionCore::new(
            "BoostMagic",
            lumeris_map_core::combat::additions::BaseKind::Passive,
            None,
            0,
            0,
        );
        c.set_var("BoostMagic", 2);
        end(fx.w(), pc, &mut c);
        assert_eq!(c.var_opt("BoostMagic"), None);
    }
}
