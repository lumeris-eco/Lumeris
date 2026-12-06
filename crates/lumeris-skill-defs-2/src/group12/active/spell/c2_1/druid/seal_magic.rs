//! Druid skill 3119: Seal Magic, a slow on the target.
//! Registered ids: 3119.

use lumeris_skill::prelude::*;

use super::seal::slow;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `slow`: move speed down on `d` for `3000 + 1000 * lv` ms (tested with Seal). RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    slow(w, d, arg, lv);
}
