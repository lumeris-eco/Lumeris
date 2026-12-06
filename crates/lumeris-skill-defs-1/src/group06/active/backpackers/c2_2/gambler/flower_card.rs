//! Gambler skill: flower card (a hit plus two follow-up hits).
//! Registered ids: 2439.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

use super::skill_break::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1` on `d` (weapon element, factor `1.0 + 0.5 * lv`), then auto-casts 2440 (delay 1000 ms) and
/// 2441 (delay 2000 ms) at `lv`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.5f32 * f32::from(lv);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    arg.auto_cast.push(create_auto_cast_info(2440, lv, 1000, 0xFF, 0xFF));
    arg.auto_cast.push(create_auto_cast_info(2441, lv, 2000, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    #[test]
    fn flower_card_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2439));
        let mut arg = fx.arg(2439, 2, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 2.0, def_type: 0, overload: 1 }]);
        let ac: Vec<_> = arg.auto_cast.iter().map(|i| (i.skill_id, i.level, i.delay, i.x, i.y)).collect();
        assert_eq!(ac, [(2440, 2, 1000, 0xFF, 0xFF), (2441, 2, 2000, 0xFF, 0xFF)]);
        fx.check_clean("2439");
    }
}
