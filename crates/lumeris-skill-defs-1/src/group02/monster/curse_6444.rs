//! Monster skill 6444: curse, fixed damage of 90 % max HP plus stiffness.
//! Registered ids: 6444.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `fix_attack_1(d, Neutral, d.max_hp * 0.9)`, then always `stiff(2000)` on `d` (no roll, no boss check).
/// RNG: the draws of `fix_attack_1` (`set_atk`: no matk draw).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(max_hp) = w.actor(d).map(|a| a.max_hp) else { return };
    fix_attack_1(w, s, d, arg, Element::Neutral, max_hp as f32 * 0.9f32);
    let b = stiff(w, arg.skill.clone(), d, 2000);
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group02::monster::poison_7500::tests::mob_on_pc;

    /// PC max HP 1000: fixed 900 (`(1000.0 * 0.9) as i32`), then stiff(2000); armor wear draw 3500 = no wear.
    #[test]
    fn curse_trace() {
        let (fx, tr, _) = mob_on_pc(6444, 1, &[3500]);
        let pc = fx.pc;
        assert_eq!(tr.first(), Some(&Tr::Fix { dmg: 900 }));
        assert_eq!(tr.last(), Some(&Tr::Apply { name: "Stiff".into(), target: pc, life: 2000 }));
        assert_eq!(fx.rng_args(), [(0, 3500)]);
    }
}
