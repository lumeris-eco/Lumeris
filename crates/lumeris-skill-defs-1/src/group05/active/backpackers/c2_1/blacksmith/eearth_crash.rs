//! Blacksmith skill 2387: earth crash, an area stun plus physical hit.
//! Registered ids: 2387.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Valid targets within 150 of the caster (`area::targets`); per target in region order a Confuse resist roll at
/// rate `32+4*lv` → `stun(2000+1000*lv)`; then `physical_attack_2(list, 2.8+0.7*lv)` once.
/// RNG: per target one resist roll `rnd(0, 99)` → [`physical_attack_2` draws].
// intentional: the roll uses the Confuse resistance but the status applied is Stun
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 2.8f32 + 0.7f32 * f32::from(lv);
    let lifetime = 2000 + 1000 * i32::from(lv);
    let rate = 32 + 4 * i32::from(lv);
    let list = area::targets(w, s, s, 150, false);
    for &act in &list {
        // resist roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Confuse, rate) {
            let b = stun(w, arg.skill.clone(), act, lifetime);
            additions::apply(w, act, b);
        }
    }
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group05::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 2387).expect("2387 registered")
    }

    /// One PC→mob physical attack on the fixture, in draw order: the hit/avoid/crit/guard rolls land a plain hit,
    /// atk 0..0, weapon wear `rnd(0,6000)` = 6000 (no wear).
    fn phys_draws() -> Vec<i32> {
        vec![6, 10, 40, 17, 0, 6000]
    }

    /// lv 1: one mob in range, rate 36: draw 35 applies Stun(3000), then a physical attack over the list with k 3.5.
    #[test]
    fn eearth_crash_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([35].into_iter().chain(phys_draws()));
        assert_eq!(fx.cast(entry(), fx.pc, fx.mob, 1), 0);
        assert_eq!(fx.rng_args().first(), Some(&(0, 99)));
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: PC_POS, r: 150, n: 2 },
                Tr::Apply { name: "Stun".into(), target: fx.mob, life: 3000 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 2.8f32 + 0.7f32, def_type: 0, overload: 2 },
            ]
        );
        fx.check_clean("2387 lv1");
    }
}
