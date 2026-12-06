//! Command skill 2362: strikes the target and plants a bomb that goes off 3 s later (skill 2378).
//! Registered ids: 2362.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, count_item, create_auto_cast_info, take_item};
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

const BOMB: u32 = 10022307;

/// A valid attack target, else -14; then takes one bomb 10022307, none → -2.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if !d.is_some_and(|d| check_valid_attack_target(w, s, d)) {
        return -14;
    }
    if count_item(w, s, BOMB) > 0 {
        take_item(w, s, BOMB, 1);
        0
    } else {
        -2
    }
}

/// One physical attack on `d` with the weapon element at 1.0; queues the auto-cast of 2378 at `lv` after 3000 ms.
/// RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, 1.0);
    arg.auto_cast.push(create_auto_cast_info(2378, lv, 3000, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn set_bomb_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2362, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        assert_eq!(fx.trace(), [phys_tr(1, 1.0, 1)]);
        assert_eq!(arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect::<Vec<_>>(), [(2378, 1, 3000)]);
    }

    /// No bomb → -2; a friendly target → -14.
    #[test]
    fn set_bomb_try_cast() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2362), fx.pc, fx.mob, 1), -2);
        assert_eq!(fx.cast(entry(2362), fx.pc, fx.pc, 1), -14);
    }
}
