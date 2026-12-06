//! Treasure Hunter skill 2340: Conth Whip, a whip multi-hit; also the shared whip helpers.
//! Registered ids: 2340.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::catch::{iai_bonus, rope};
use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

/// Attack type value of a slash.
pub(crate) const SLASH: u8 = 1;

/// Hits per level (the 7th entry, 10, is unreachable).
const TIMES: [usize; 7] = [0, 2, 3, 4, 5, 6, 10];

/// Rope else -5; a valid attack target else -14 (skills 2340 and 2427).
pub(crate) fn rope_valid(w: &World, s: ActorKey, d: Option<ActorKey>) -> i32 {
    if !rope(w, s) {
        return -5;
    }
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// Sets `arg_type = Attack`, `attack_type = SLASH`, `delay_rate = 4.5`, then one `physical_attack_2` with `d` listed
/// `n` times and the weapon element (the whip multi-hits).
pub(crate) fn whip_hits(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, n: usize, factor: f32) {
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = SLASH;
    arg.delay_rate = 4.5;
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &vec![d; n], arg, element, factor);
}

/// Rope else -5; a valid attack target else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    rope_valid(w, s, d)
}

/// `factor = 1.0 + 0.1 * lv + 0.1 * lv(992)`, `[_, 2, 3, 4, 5, 6][lv]` slash hits on `d`, `delay_rate` 4.5.
/// RNG: [`physical_attack_2` draws] per hit.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the hit table ends the skill here
    let Some(&n) = TIMES.get(usize::from(lv)) else { return };
    let factor = 1.0f32 + 0.1f32 * f32::from(lv) + iai_bonus(w, s);
    whip_hits(w, s, d, arg, n, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::tests::hand2;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{entry, phys};

    /// lv 2: 3 hits at 1.2, SLASH, `delay_rate` 4.5.
    #[test]
    fn conth_whip_lv2_trace() {
        let mut fx = SkillFixture::new();
        hand2(&mut fx);
        fx.script(phys(3));
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2340));
        let mut arg = fx.arg(2340, 2, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 3, element: 0, atk_bonus: 1.0f32 + 0.1f32 * 2.0, def_type: 0, overload: 2 }]);
        assert_eq!((arg.attack_type, arg.delay_rate), (SLASH, 4.5));
        fx.check_clean("2340");
    }

    #[test]
    fn conth_whip_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2340), fx.pc, fx.mob, 1), -5);
        hand2(&mut fx);
        assert_eq!(fx.cast(entry(2340), fx.pc, fx.pc, 1), -14);
    }
}
