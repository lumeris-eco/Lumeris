//! Skill 2354: Gravity, pulls targets on a diamond around the caster and hits them physically and with earth magic.

use lumeris_map_core::combat::damage::{magic_attack_6, physical_attack_2};
use lumeris_map_core::combat::geom::{calc_pos_hash_code, get_xy_diff};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, push_back};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::a_storm_sword::{add_same_actor, weapon_element};

/// The target cells: a radius-2 diamond without the centre, compared through `calc_pos_hash_code(x, y, 2)`.
const RANGE: [(i32, i32); 12] = [(1, 0), (2, 0), (-1, 0), (-2, 0), (1, 1), (0, 1), (-1, 1), (0, 2), (1, -1), (0, -1), (-1, -1), (0, -2)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `f = 2 + 0.5 * lv`; every valid actor within 250 of the caster on a diamond cell is taken and pushed back 4 at
/// once (the diff is read before each push); then `physical_attack_2` with the weapon element and `f`,
/// `magic_attack_6(args2, Earth, f)` and `add_same_actor`.
/// RNG: [push-back draws: none, the diamond has no (0,0) cell] → [physical attack draws] → [magic attack draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let f = 2.0f32 + 0.5f32 * f32::from(lv);
    let Some((map_id, sx, sy)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let mut real = Vec::new();
    for a in area::area(w, s, 250, false) {
        if !check_valid_attack_target(w, s, a) {
            continue;
        }
        let Some(p) = w.resolve(a).map(|x| (x.actor.x, x.actor.y)) else { continue };
        let (dx, dy) = get_xy_diff(info, (sx, sy), p);
        let h = calc_pos_hash_code(dx, dy, 2);
        if RANGE.iter().any(|&(x, y)| calc_pos_hash_code(x, y, 2) == h) {
            real.push(a);
            push_back(w, s, a, 4);
        }
    }
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &real, arg, e, f);
    let mut args2 = arg.partial_clone();
    magic_attack_6(w, s, &real, &mut args2, Element::Earth, f);
    add_same_actor(arg, &args2);
}

#[cfg(test)]
mod tests {
    use super::super::a_storm_sword::fx::*;
    use super::*;

    /// The adjacent mob (diff (1,0)) is pushed and hit by both attacks; one merged entry.
    #[test]
    fn gravity_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain(MAG));
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, a) = cast(&mut fx, 2354, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(
            fx.trace(),
            [
                Tr::PushBack { n: 4 },
                Tr::Phys { n: 1, element: 0, atk_bonus: 2.5, def_type: 0, overload: 2 },
                Tr::Magic { n: 1, element: 4, k: 2.5 },
                Tr::Remove { name: "Relement".into() },
            ]
        );
        assert_eq!(fx.rng_args().len(), 8);
        assert_eq!(a.affected_actors, [mob]);
        fx.check_clean("2354");
    }
}
