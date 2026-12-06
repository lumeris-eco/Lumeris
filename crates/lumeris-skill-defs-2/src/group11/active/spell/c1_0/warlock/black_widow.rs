//! Warlock skill Black Widow: a dark hit that leaves the Darks mark.
//! Registered ids: 3083.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    cvat_try_cast(w, s, d)
}

/// Marks the target first (effect 5081, `darks = 1`; skipped when already marked), so the mark lands even on a
/// miss; then a dark magic attack with factor `1.0 + 0.2*lv`. RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.resolve(d).is_some_and(|a| a.actor.darks != 1) {
        send_effect(w, d, 5081);
        if let Ok(a) = w.actor_mut(d) {
            a.darks = 1;
        }
    }
    magic_attack_1(w, s, d, arg, Element::Dark, 1.0f32 + 0.2f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn black_widow_lv1_marks() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3083, pc, mob, 1).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Dark, 1.2));
        assert_eq!(fx.t.w.actor(mob).map(|a| a.darks), Ok(1));
        assert_eq!(try_only(&mut fx, 3083, pc, Some(pc), 1), -14);
    }
}
