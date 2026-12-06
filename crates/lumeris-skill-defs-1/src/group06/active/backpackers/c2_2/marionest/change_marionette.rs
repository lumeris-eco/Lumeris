//! Marionest skill 980: Change Marionette, a passive marker.
//! Registered ids: 980.

use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::blackleg::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the active passive "ChangeMarionette" on the caster with empty handlers. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, s, arg, "ChangeMarionette");
}

#[cfg(test)]
mod tests {
    #[test]
    fn change_marionette_trace() {
        crate::group06::active::backpackers::c2_2::gambler::blackleg::tests::check_marker(980, "ChangeMarionette");
    }
}
