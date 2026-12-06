//! FoodFighter: a passive that boosts healing from food.
//! Registered ids: 904.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive "FoodFighter"; item use and the medicine skills read its `FoodFighter` variable.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "FoodFighter", true, start, end);
}

/// Stores `(0.1 + 0.05 * lv) * 100` (f32, truncated to i32) in the `FoodFighter` variable.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let factor = 0.1f32 + 0.05f32 * f32::from(level(c));
    c.set_var("FoodFighter", cast_i32_f32(factor * 100f32));
}

/// Drops the variable.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "FoodFighter");
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{run, var};

    /// Strict f32 math, then truncated: lv 1..5 → 15, 20, 25, 30, 35.
    #[test]
    fn food_fighter_variable_per_level() {
        for (lv, want) in [(1, 15), (2, 20), (3, 25), (4, 30), (5, 35)] {
            let mut fx = SkillFixture::new();
            fx.script([]);
            let pc = fx.pc;
            run(&mut fx, 904, pc, pc, lv);
            assert_eq!(var(&fx, pc, "FoodFighter", "FoodFighter"), Some(want), "lv {lv}");
            assert!(fx.rng_args().is_empty());
            additions::remove(&mut fx.t.w, pc, "FoodFighter");
            fx.check_clean("904");
        }
    }
}
