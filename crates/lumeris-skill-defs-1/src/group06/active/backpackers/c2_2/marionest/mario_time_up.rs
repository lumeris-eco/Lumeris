//! Marionest skill 976: Mario Time Up, a passive marker.
//! Registered ids: 976.

use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::blackleg::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the active passive "MarioTimeUp" on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // the passive has no effect of its own (the marionette timer is not changed), so no start handler is attached and
    // any holder, PC or not, just gets the marker
    marker(w, s, arg, "MarioTimeUp");
}

#[cfg(test)]
mod tests {
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    #[test]
    fn mario_time_up_trace() {
        crate::group06::active::backpackers::c2_2::gambler::blackleg::tests::check_marker(976, "MarioTimeUp");
    }

    /// A mob holder just gets the passive.
    #[test]
    fn mario_time_up_non_pc_holder() {
        let mut fx = lumeris_skill::testkit::SkillFixture::new();
        let (mob, e) = (fx.mob, entry(976));
        let mut arg = fx.arg(976, 1, mob, mob);
        fx.t.step(|w| (e.proc)(w, mob, mob, &mut arg, 1));
        assert!(lumeris_map_core::combat::additions::has(&fx.t.w, mob, "MarioTimeUp"));
    }
}
