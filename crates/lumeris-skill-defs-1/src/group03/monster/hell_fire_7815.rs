//! Monster skill 7815: a fire cone in the caster's facing.
//! Registered ids: 7815.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::prelude::*;

use crate::group03::monster::mob_is_sen_7764::{Cone, cone_targets};

/// Cone cells, 3 rings deep, per facing in `ActorDirection` order (S, SW, W, NW, N, NE, E, SE).
// one constant table shared by every cast
const CONE: Cone = [
    &[(1, -1), (0, -1), (-1, -1), (2, -2), (1, -2), (0, -2), (-1, -2), (-2, -2), (3, -3), (2, -3), (1, -3), (0, -3), (-1, -3), (-2, -3), (-3, -3)],
    &[(-1, 0), (-2, 0), (-3, 0), (0, -1), (-1, -1), (-2, -1), (0, -2), (-1, -2), (0, -3)],
    &[(-1, 1), (-1, 0), (-1, -1), (-2, 2), (-2, 1), (-2, 0), (-2, -1), (-2, -2), (-3, 3), (-3, 2), (-3, 1), (-3, 0), (-3, -1), (-3, -2), (-3, -3)],
    &[(-1, 0), (-2, 0), (-3, 0), (0, 1), (-1, 1), (-2, 1), (0, 2), (-1, 2), (0, 3)],
    &[(1, 1), (0, 1), (-1, 1), (2, 2), (1, 2), (0, 2), (-1, 2), (-2, 2), (3, 3), (2, 3), (1, 3), (0, 3), (-1, 3), (-2, 3), (-3, 3)],
    &[(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2), (0, 3)],
    &[(1, 1), (1, 0), (1, -1), (2, 2), (2, 1), (2, 0), (2, -1), (2, -2), (3, 3), (3, 2), (3, 1), (3, 0), (3, -1), (3, -2), (3, -3)],
    &[(1, 0), (2, 0), (3, 0), (0, -1), (1, -1), (2, -1), (0, -2), (1, -2), (0, -3)],
];

/// No pre-cast check.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8, _mob_use: bool) {}

/// The facing cone (radius 300, 3 rings) from `cone_targets`, then `physical_attack_2(list, Fire, 2.0)`.
/// RNG: [`physical_attack_2` draws]. `mob_use` is not read.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, _mob_use: bool) {
    let Some(list) = cone_targets(w, s, 300, 3, &CONE) else { return };
    physical_attack_2(w, s, &list, arg, Element::Fire, 2.0f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Mob facing NorthWest (dir 135): (-1, 0) and (-1, 1) are both cells of the NW table.
    #[test]
    fn hell_fire_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.dir = 135;
        }
        fx.script(PHYS.into_iter().chain(PHYS));
        cast(&mut fx, 7815, mob, pc, 1);
        assert_eq!(fx.rng_args().len(), 8);
        assert_eq!(fx.trace()[1], Tr::Phys { n: 2, element: Element::Fire as u8, atk_bonus: 2.0, def_type: 0, overload: 2 });
        fx.check_clean("7815");
    }

    /// Two casts use the same constant cone table.
    #[test]
    fn hell_fire_static_table() {
        assert_eq!(CONE.map(<[(i32, i32)]>::len), [15, 9, 15, 9, 15, 9, 15, 9]);
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        for _ in 0..2 {
            fx.script([]);
            cast(&mut fx, 7815, mob, pc, 1);
            assert!(fx.rng_args().is_empty(), "facing South: nobody in the cone");
        }
    }
}
