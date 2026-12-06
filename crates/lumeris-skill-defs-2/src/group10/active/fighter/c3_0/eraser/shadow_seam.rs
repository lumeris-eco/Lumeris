//! Eraser skill Shadow Seam: a recast lock on the caster.
//! Registered ids: 2529.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

const LIFETIME: [i32; 6] = [0, 5000, 8000, 10000, 13000, 15000];

/// -30 while the caster has `"ShadowSeam"`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "ShadowSeam") { -30 } else { 0 }
}

/// Puts "ShadowSeam" on the caster for `LIFETIME[lv]` ms, a recast lock only. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level outside the table does nothing
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    additions::apply(w, s, default_buff(arg.skill.clone(), "ShadowSeam", life, life, FnBehavior::default()));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::cast;

    #[test]
    fn shadow_seam_lv2_trace_and_lock() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2529, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ShadowSeam".into(), target: pc, life: 8000 }]);
        assert_eq!(cast(&mut fx, 2529, 2, pc, pc), -30);
        assert!(fx.rng_args().is_empty());
    }
}
