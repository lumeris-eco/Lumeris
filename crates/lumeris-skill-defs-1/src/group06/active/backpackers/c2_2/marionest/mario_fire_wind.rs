//! Marionest skill 2333: Mario Fire Wind, a marionette element AoE.
//! Registered ids: 2333.

use lumeris_skill::prelude::*;

use super::mario_earth_water::mario_aoe;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Partner Circuit machine 10030001, own Flame lizard 10013850; hits with Earth (intentional, see `mario_aoe`).
/// RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    mario_aoe(w, s, arg, lv, 10030001, 10013850);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group06::active::backpackers::c2_2::marionest::mario_earth_water::tests::{cast_factor, set_marionette};

    /// Earth element; lv 2 with the own Flame lizard: 0.6 + 2.2.
    #[test]
    fn mario_fire_wind_lv2_trace_earth() {
        let mut fx = SkillFixture::new();
        set_marionette(&mut fx, 10013850);
        assert_eq!(cast_factor(&mut fx, 2333, 2), Some(0.4f32 + 0.1f32 * 2.0 + (2.0f32 + 0.1f32 * 2.0)));
        fx.check_clean("2333");
    }
}
