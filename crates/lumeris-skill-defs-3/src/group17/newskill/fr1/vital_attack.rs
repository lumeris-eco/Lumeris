//! Vital Attack: a weapon hit with a chance of an extra Neutral hit.
//! Registered ids: 2126.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::{effect_on, weapon_element};

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `rnd(0, 100) < 20` and a PC caster → an extra Neutral `physical_attack_1` on a clone with factor 2.9 + 0.3 * lv
/// and effect 8059 on d; then `physical_attack_1` with the weapon element and factor 1.9 + 0.3 * lv.
/// RNG: one `rnd(0, 100)` → [extra `physical_attack_1` draws] → [`physical_attack_1` draws].
// intentional: the extra hit's arg is never sent, so its damage is dealt without a number (client-visible)
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let f = 1.9f32 + 0.3f32 * f32::from(lv);
    // drawn for every caster type; the PC check comes after
    if w.rnd(0, 100) < 20 && w.pc(s).is_ok() {
        let mut add = arg.partial_clone();
        physical_attack_1(w, s, d, &mut add, Element::Neutral, 2.9f32 + 0.3f32 * f32::from(lv));
        effect_on(w, s, d, 8059);
    }
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, f);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    /// Roll 50: no extra hit.
    #[test]
    fn vital_attack_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([50].into_iter().chain(PHYS));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2126, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 1.9f32 + 0.3f32, def_type: 0, overload: 1 }]);
        assert_eq!(fx.rng_args()[0], (0, 100));
        fx.check_clean("2126");
    }

    /// Roll 10 for a PC: two hits, the extra one Neutral.
    #[test]
    fn vital_attack_extra_hit() {
        let mut fx = SkillFixture::new();
        fx.script([10].into_iter().chain(PHYS).chain(PHYS));
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2126, pc, mob, 1);
        assert_eq!(
            fx.trace(),
            [
                Tr::Phys { n: 1, element: 0, atk_bonus: 2.9f32 + 0.3f32, def_type: 0, overload: 1 },
                Tr::Phys { n: 1, element: 0, atk_bonus: 1.9f32 + 0.3f32, def_type: 0, overload: 1 },
            ]
        );
        assert_eq!(fx.rng_args().len(), 13);
        fx.check_clean("2126 extra");
    }
}
