//! Marionest skill 2332: Mario Water Fire, a marionette element AoE.
//! Registered ids: 2332.

use lumeris_skill::prelude::*;

use super::mario_earth_water::mario_aoe;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Partner Flame lizard 10013850, own Fishman 10019400; hits with Earth (intentional, see `mario_aoe`).
/// RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    mario_aoe(w, s, arg, lv, 10013850, 10019400);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group06::active::backpackers::c2_2::marionest::mario_earth_water::tests::{cast_factor, set_marionette};

    /// Earth element; lv 2 with the own Fishman: 0.6 + 2.2.
    #[test]
    fn mario_water_fire_lv2_trace_earth() {
        let mut fx = SkillFixture::new();
        set_marionette(&mut fx, 10019400);
        assert_eq!(cast_factor(&mut fx, 2332, 2), Some(0.4f32 + 0.1f32 * 2.0 + (2.0f32 + 0.1f32 * 2.0)));
        fx.check_clean("2332");
    }
}
