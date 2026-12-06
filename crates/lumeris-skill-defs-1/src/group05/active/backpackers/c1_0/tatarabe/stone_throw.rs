//! Tatarabe skill 2177: a stone toss that may stiffen the target.
//! Registered ids: 2177.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1` on `d` with the weapon element, factor `0.6 + 0.1 * lv`, then
/// `can_addition_apply_default(Stiff, 18 + 2 * lv)` → `stiff(3000)`.
/// RNG: [`physical_attack_1` draws] → one `rnd(0, 99)` in `can_addition_apply_default` (none on a boss).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 0.6f32 + 0.1f32 * f32::from(lv);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
    let rate = 18 + 2 * i32::from(lv);
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stiff, rate) {
        let b = stiff(w, arg.skill.clone(), d, 3000);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 2177).expect("2177 registered")
    }

    /// One PC→mob physical attack on the fixture, in engine draw order: hit/avoid/crit/guard rolls Hit, atk 0..0,
    /// weapon wear `rnd(0,6000)` = 6000 (no wear).
    fn phys_draws() -> Vec<i32> {
        vec![6, 10, 40, 17, 0, 6000]
    }

    /// The physical hit, then the Stiff roll: lv 1 = k 0.7, rate 20; draw 19 < 20 applies Stiff(3000) on the mob.
    #[test]
    fn stone_throw_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws().into_iter().chain([19]));
        assert_eq!(fx.cast(entry(), fx.pc, fx.mob, 1), 0);
        let args = fx.rng_args();
        assert_eq!(args.last(), Some(&(0, 99)));
        assert_eq!(
            fx.trace(),
            [
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 0.6f32 + 0.1f32, def_type: 0, overload: 1 },
                Tr::Apply { name: "Stiff".into(), target: fx.mob, life: 3000 },
            ]
        );
        fx.check_clean("2177 lv1");
    }

    /// Draw 20 is not below rate 20: no Stiff.
    #[test]
    fn stone_throw_roll_fails() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws().into_iter().chain([20]));
        fx.cast(entry(), fx.pc, fx.mob, 1);
        fx.rng_args();
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Apply { .. })));
    }
}
