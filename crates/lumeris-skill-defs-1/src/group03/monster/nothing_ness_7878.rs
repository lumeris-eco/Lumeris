//! NothingNess: a Dark burst around the target, split over the targets hit.
//! Registered ids: 7878.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Targets within 100 of `d` (`d` included) that pass `check_valid_attack_target`, then `magic_attack` Dark
/// with k `4.0 / count`. RNG: the `magic_attack` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, d, 100, true);
    // an empty list returns before `4.0 / 0`; an attack on no targets would draw nothing anyway
    if list.is_empty() {
        return;
    }
    magic_attack_6(w, s, &list, arg, Element::Dark, 4.0f32 / list.len() as f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Centred on the PC: PC, mob and partner within 100; the attack-target check keeps PC and partner:
    /// k = 4.0 / 2.
    #[test]
    fn nothing_ness_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG; 2]);
        cast(&mut fx, 7878, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0); 2]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Area { center: PC_POS, r: 100, n: 3 }, Tr::Magic { n: 2, element: Element::Dark as u8, k: 2.0 }]
        );
        fx.check_clean("7878");
    }

    /// An empty list (which would divide by zero): no target, no attack, no draw.
    #[test]
    fn nothing_ness_empty_list_guard() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        // the mob casts on itself: its area holds PC and partner only at 100, and they are moved away
        for k in [pc, fx.partner] {
            if let Ok(a) = fx.t.w.actor_mut(k) {
                a.x += 3000;
            }
        }
        cast(&mut fx, 7878, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Magic { .. })));
    }
}
