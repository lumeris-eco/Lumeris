//! Roar: a stunning shout around the cast cell.
//! Registered ids: 7874.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Targets in the 500 box around the cast cell that pass `check_valid_attack_target`; each gets a Stun roll
/// at rate 50 → Stun for 5000 ms; then `magic_attack` Neutral with k 1.8 over the list.
/// RNG: one `rnd(0, 99)` roll per target in order, then the `magic_attack` draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let list = area::targets_xy(w, s, x, y, 500);
    for &i in &list {
        // one roll per target
        if can_addition_apply_default(w, s, i, DefaultAdditions::Stun, 50) {
            let b = stun(w, arg.skill.clone(), i, 5000);
            additions::apply(w, i, b);
        }
    }
    magic_attack_6(w, s, &list, arg, Element::Neutral, 1.8f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC roll 49 stuns (5000 ms), partner roll 50 does not; both stun rolls come before the `magic_attack`
    /// (the stunned PC adds the `armor_worn` roll).
    #[test]
    fn roar_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([49, 50, MAG, 3500, MAG]);
        cast_at_pc(&mut fx, 7874, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99), (0, 99), (0, 0), (0, 3500), (0, 0)]);
        assert_eq!(
            fx.trace()[..3],
            [
                Tr::Area { center: PC_POS, r: 500, n: 3 },
                Tr::Apply { name: "Stun".into(), target: pc, life: 5000 },
                Tr::Magic { n: 2, element: Element::Neutral as u8, k: 1.8 },
            ]
        );
        fx.check_clean("7874");
    }
}
