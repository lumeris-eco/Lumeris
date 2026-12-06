//! Strike Spear: hits everything in a line in front of the caster.
//! Registered ids: 2249.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::get_vaild_attack_target;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::{rot_rect, weapon_element};

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The valid targets of the 400×200 rectangle in front of the caster take `physical_attack_2` with the weapon
/// element and factor 2 + 0.4 * lv. RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let list = get_vaild_attack_target(w, s, &rot_rect(w, s, 400));
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, e, 2.0f32 + 0.4f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    /// Facing east (dir 270 → rotation 0°): the mob one cell east is inside, the far one is not.
    #[test]
    fn strike_spear_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        mob_at(fx.w(), 10050 + 600, 10050);
        mob_at(fx.w(), 10050 - 100, 10050);
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        let (r, a) = cast(&mut fx, 2249, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 2.4, def_type: 0, overload: 2 }]);
        assert_eq!(fx.rng_args().len(), 6);
        assert_eq!(a.affected_actors, [mob]);
        fx.check_clean("2249");
    }
}
