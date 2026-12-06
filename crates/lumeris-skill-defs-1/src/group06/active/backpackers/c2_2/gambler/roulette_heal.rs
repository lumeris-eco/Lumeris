//! Gambler skill: roulette heal (heals a random number of allies).
//! Registered ids: 3287.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The actors within 100 of the caster (`area`) that are not valid attack targets, in area order; `k = rnd(0, n - 1)`;
/// the first `k` of them get `magic_attack_6` with Holy and factor `-(1.0 + 0.6 * lv)`.
/// RNG: one `rnd(0, n - 1)` draw, then [`magic_attack_6` draws per healed entry].
// `rnd` includes both bounds: with no ally `rnd(0, -1)` acts as `rnd(0, 0)` and returns 0 (no error), and
// `rnd(0, n - 1)` can return n - 1.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = -(1.0f32 + 0.6f32 * f32::from(lv));
    let real: Vec<_> = area(w, s, 100, false).into_iter().filter(|&a| !check_valid_attack_target(w, s, a)).collect();
    let n = i32::try_from(real.len()).unwrap_or(i32::MAX);
    let k = w.rnd(0, n - 1); // how many to heal
    let heal = &real[..usize::try_from(k).unwrap_or(0).min(real.len())];
    magic_attack_6(w, s, heal, arg, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// Only the partner is no valid target around the PC (the mob is): n 1, one draw `rnd(0, 0)`; k 0 heals nobody.
    #[test]
    fn roulette_heal_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        assert_eq!(fx.cast(entry(3287), fx.pc, fx.pc, 1), 0);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 0, element: Element::Holy as u8, k: -1.6 }]);
        fx.check_clean("3287");
    }

    /// No ally (n == 0): `rnd(0, -1)` acts as `rnd(0, 0)` and returns 0, so there is one draw and nobody is
    /// healed.
    #[test]
    fn roulette_heal_no_ally() {
        let mut fx = SkillFixture::new();
        let partner = fx.partner;
        if let Ok(a) = fx.t.w.actor_mut(partner) {
            a.x = 30000;
        }
        fx.script([0]);
        assert_eq!(fx.cast(entry(3287), fx.pc, fx.pc, 1), 0);
        assert_eq!(fx.rng_args(), [(0, -1)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 0, element: Element::Holy as u8, k: -1.6 }]);
    }

    /// `rnd(0, n - 1)` reaches n - 1 = 1, so the first of two allies is healed.
    #[test]
    fn roulette_heal_inclusive_bound() {
        let mut fx = SkillFixture::new();
        let partner = fx.partner;
        if let Ok(a) = fx.t.w.actor_mut(partner) {
            a.x = 10100;
        }
        let mob = fx.mob;
        // the mob is no target either: it has the Dead flag
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.buff.set(lumeris_db::buff::BuffFlag::Dead, true);
        }
        fx.script([1, 0, 6000]);
        assert_eq!(fx.cast(entry(3287), fx.pc, fx.pc, 3), 0);
        assert_eq!(fx.rng_args()[0], (0, 1));
        assert_eq!(fx.trace()[0], Tr::Magic { n: 1, element: Element::Holy as u8, k: -(1.0f32 + 0.6f32 * 3.0) });
    }
}
