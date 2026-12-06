//! All Rate Up: raises the success rate of status additions.
//! Registered ids: 949.

use lumeris_map_core::combat::additions::{self, concrete::default_passive_skill};
use lumeris_map_core::combat::skill_util::RateBuff;
use lumeris_skill::prelude::*;

const RATE: [f32; 6] = [0.0, 1.4, 1.6, 1.8, 1.9, 1.95];

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies "AllRateUp" as a `default_passive_skill` carrying a `RateBuff` with `rate[level]`; `can_addition_apply`
/// multiplies by that rate. Start/end are empty. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level above 5 clamps to the last table entry
    let rate = RATE[usize::from(lv).min(RATE.len() - 1)];
    // a passive-class addition, so `cast_passive_skills` ends it
    let mut b = default_passive_skill(arg.skill.clone(), "AllRateUp", true);
    b.beh.push(Box::new(RateBuff { rate }));
    additions::apply(w, s, b);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::skill_util::addition;

    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    #[test]
    fn all_rate_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 949, pc, pc, 2).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AllRateUp".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(addition(&fx.t.w, pc, "AllRateUp").and_then(|b| b.behavior::<RateBuff>()).map(|r| r.rate), Some(1.6));
        fx.check_clean("949");
    }

    /// A level above 5 clamps the rate to the last entry.
    #[test]
    fn all_rate_up_edge_level_clamped() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        cast(&mut fx, 949, pc, pc, 6);
        assert_eq!(addition(&fx.t.w, pc, "AllRateUp").and_then(|b| b.behavior::<RateBuff>()).map(|r| r.rate), Some(1.95));
    }
}
