//! Gladiator skill Zillion Blade: a heavy slash, on an area at odd levels and on one target at even levels.
//! Registered ids: 2534.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::speed_hit::KENSEI;
use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;
use crate::group10::active::fighter::c3_0::eraser::venom_blast::known_lv;

const FACTOR: [f32; 6] = [0.0, 10.0, 20.0, 22.4, 35.0, 42.0];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// With Ken Sei known: 6 next combos. Odd levels hit the valid targets of a 100-unit area around `d`, even levels
/// `[d]` alone; SLASH; one `physical_attack_2`, k `FACTOR[lv]`. RNG: [`physical_attack_2` draws] per target.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level outside the table does nothing
    let Some(&factor) = FACTOR.get(usize::from(lv)) else { return };
    if w.pc(s).ok().and_then(|p| known_lv(p, KENSEI.0, KENSEI.1)).is_some() {
        for id in [2527, 2400, 2115, 2201, 2202, 2235] {
            set_next_combo_skill(w, s, id);
        }
    }
    let actors = area::area(w, d, 100, true);
    let affected =
        if lv % 2 == 1 { actors.into_iter().filter(|&i| check_valid_attack_target(w, s, i)).collect() } else { vec![d] };
    arg.attack_type = AttackType::Slash as u8;
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &affected, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, run};

    /// lv 1 (odd): the valid actors around the mob (only the mob) take physical k 10.
    #[test]
    fn zillion_blade_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS);
        let arg = run(&mut fx, 2534, 1, pc, mob);
        assert_eq!(arg.attack_type, AttackType::Slash as u8);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 10.0, def_type: 0, overload: 2 }]);
        fx.rng_args();
    }

    /// lv 2 (even): `[d]` unvalidated, k 20.
    #[test]
    fn zillion_blade_lv2_single() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS);
        run(&mut fx, 2534, 2, pc, mob);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 20.0, def_type: 0, overload: 2 }]);
        fx.rng_args();
    }
}
