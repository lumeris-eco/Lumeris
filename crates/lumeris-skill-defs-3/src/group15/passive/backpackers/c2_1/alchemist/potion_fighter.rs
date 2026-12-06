//! Potion Fighter (Alchemist passive): holds the item-heal bonus value.
//! Registered ids: 909.

use crate::group15::passive::advance_novice::joker::full_weapon_master::passive;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive `"PotionFighter"` on the caster. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, s, arg, "PotionFighter", Some(start), Some(end));
}

/// `([0, 0.14, 0.17, 0.2, 0.25, 0.33][lv] * 100.0) as i32`, computed in f32.
const VALUES: [i32; 6] = [0, 14, 17, 20, 25, 33];

/// Sets the `"PotionFighter"` variable; the item heal reads it.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    // a level above 5 has no table entry (no shipped skill data has one); no value is set
    let Some(&v) = VALUES.get(lv_index(c)) else { return };
    c.vars.retain(|(k, _)| k != "PotionFighter");
    c.set_var("PotionFighter", v);
}

/// Removes the `"PotionFighter"` variable.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "PotionFighter");
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 5: the passive holds `PotionFighter` = 33.
    #[test]
    fn potion_fighter_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 909, 5, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PotionFighter".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, pc, "PotionFighter", "PotionFighter"), Some(33));
        fx.check_clean("909");
    }

    /// The f32 table gives 14/17/20/25/33.
    #[test]
    fn potion_fighter_table_is_float32() {
        for (i, f) in [0f32, 0.14, 0.17, 0.2, 0.25, 0.33].into_iter().enumerate() {
            assert_eq!(lumeris_map_core::combat::numcast::cast_i32_f32(f * 100.0), VALUES[i]);
        }
    }
}
