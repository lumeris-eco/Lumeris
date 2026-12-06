//! Divine Breaker: heavy single-target holy magic that ignores defence except on bosses.
//! Registered ids: 3414.

use lumeris_map_core::combat::additions::concrete::is_boss;
use lumeris_map_core::combat::damage::{DefType, magic_attack_1, magic_attack_4};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Holy magic on `d`, factor 20 + 3 * lv: ignoring all defence on a non-boss, normal on a boss. Random draws: those
/// of the magic attack.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 20.0f32 + 3.0f32 * f32::from(lv);
    if is_boss(w, d) {
        magic_attack_1(w, s, d, arg, Element::Holy, factor);
    } else {
        magic_attack_4(w, s, d, arg, DefType::IgnoreAll, Element::Holy, factor);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    #[test]
    fn devine_breaker_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1());
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3414, 1, pc, mob), 0);
        assert!(fx.trace().contains(&magic(1, Element::Holy, 23.0)));
        assert_eq!(fx.rng_args().len(), 2);
    }
}
