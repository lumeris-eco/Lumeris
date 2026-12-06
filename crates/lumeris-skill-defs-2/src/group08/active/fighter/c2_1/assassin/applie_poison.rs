//! Assassin skill AppliePoison: coats the weapon so hits may poison.
//! Registered ids: 2044.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::take_one;

/// Takes one poison 10000302, else -2.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if take_one(w, s, 10000302) { 0 } else { -2 }
}

/// Puts the marker buff "AppliePoison" (`50000*lv` ms) on `d`; the physical attack path reads it and may poison the
/// target of each hit. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 50000 * i32::from(lv);
    additions::apply(w, d, default_buff(arg.skill.clone(), "AppliePoison", life, life, FnBehavior::default()));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn applie_poison_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 2044, pc, pc, 2);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AppliePoison".into(), target: pc, life: 100_000 }]);
        assert!(fx.rng_args().is_empty());
    }

    #[test]
    fn applie_poison_try_cast_no_item() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2044, pc, pc, 1).0, -2);
    }
}
