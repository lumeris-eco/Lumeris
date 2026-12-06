//! Treasure Hunter skill 960: Good Lucky, a passive marker.
//! Registered ids: 960.

use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::blackleg::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the active passive "GoodLucky" on the caster with empty handlers. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, s, arg, "GoodLucky");
}

#[cfg(test)]
mod tests {
    #[test]
    fn good_lucky_trace() {
        crate::group06::active::backpackers::c2_2::gambler::blackleg::tests::check_marker(960, "GoodLucky");
    }
}
