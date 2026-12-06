//! Machinery skill 2425: Robot Lovage Cannon, a beam in front of the caster while a robot pet is out.
//! Registered ids: 2425.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::prelude::*;

use super::robot_amobm::robot;
use super::robot_fire_radiation::{Fan, fan_targets};
use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

// intentional: the NorthEast row lists (2,2) and (4,5) twice and misses (3,2) and (5,5), so it hits 13 cells where
// the other diagonals hit 15; the client shows the same reach.
const RANGE: Fan = [
    &[(1, -1), (0, -1), (-1, -1), (1, -2), (0, -2), (-1, -2), (1, -3), (0, -3), (-1, -3), (1, -4), (0, -4), (-1, -4), (1, -5), (0, -5), (-1, -5)],
    &[(-1, 0), (0, -1), (-1, -1), (-2, -1), (-1, -2), (-2, -2), (-3, -2), (-2, -3), (-3, -3), (-4, -3), (-3, -4), (-4, -4), (-5, -4), (-4, -5), (-5, -5)],
    &[(-1, 1), (-1, 0), (-1, -1), (-2, 1), (-2, 0), (-2, -1), (-3, 1), (-3, 0), (-3, -1), (-4, 1), (-4, 0), (-4, -1), (-5, 1), (-5, 0), (-5, -1)],
    &[(-1, 0), (0, 1), (-1, 1), (-2, 1), (-1, 2), (-2, 2), (-3, 2), (-2, 3), (-3, 3), (-4, 3), (-3, 4), (-4, 4), (-5, 4), (-4, 5), (-5, 5)],
    &[(1, 1), (0, 1), (-1, 1), (1, 2), (0, 2), (-1, 2), (1, 3), (0, 3), (-1, 3), (1, 4), (0, 4), (-1, 4), (1, 5), (0, 5), (-1, 5)],
    &[(1, 0), (0, 1), (1, 1), (2, 1), (1, 2), (2, 2), (2, 2), (2, 3), (3, 3), (4, 3), (3, 4), (4, 4), (5, 4), (4, 5), (4, 5)],
    &[(1, 1), (1, 0), (1, -1), (2, 1), (2, 0), (2, -1), (3, 1), (3, 0), (3, -1), (4, 1), (4, 0), (4, -1), (5, 1), (5, 0), (5, -1)],
    &[(1, 0), (0, -1), (1, -1), (2, -1), (1, -2), (2, -2), (3, -2), (2, -3), (3, -3), (4, -3), (3, -4), (4, -4), (5, -4), (4, -5), (5, -5)],
];

/// Castable only with a robot pet out; otherwise -54.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if robot(w, s) { 0 } else { -54 }
}

/// A 3x5 beam (on diagonals a 15-cell band) in front of the caster within 600, one `physical_attack_2` with the
/// weapon element and factor `1.2 + 0.25 * lv`. RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.2f32 + 0.25f32 * f32::from(lv);
    let Some(list) = fan_targets(w, s, 600, 6, &RANGE) else { return };
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry, mob_at};

    /// Facing East: the fixture mob (1 cell east) and one 5 cells east are hit, one 6 cells east is not.
    #[test]
    fn robot_lovage_cannon_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        mob_at(fx.w(), 10550, 10050);
        mob_at(fx.w(), 10650, 10050);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 270;
        }
        fx.script(PHYS.repeat(2));
        assert_eq!(fx.cast(entry(2425), pc, mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace()[1], Tr::Phys { n: 2, element: 0, atk_bonus: 1.45, def_type: 0, overload: 2 });
        fx.check_clean("2425");
    }

    /// The NorthEast row misses (5,5) and (3,2), while the reflected cell (5,-5) is hit facing SouthEast.
    #[test]
    fn robot_lovage_cannon_ne_misses_5_5() {
        let mut fx = SkillFixture::new();
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2425));
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.x = 0;
        }
        let ne = mob_at(fx.w(), 10550, 9550);
        mob_at(fx.w(), 10350, 10250);
        let se = mob_at(fx.w(), 10550, 10550);
        let mut arg = fx.arg(2425, 1, pc, ne);
        for (dir, n, script) in [(225u16, 0usize, vec![]), (315, 1, PHYS.to_vec())] {
            if let Ok(a) = fx.t.w.actor_mut(pc) {
                a.dir = dir;
            }
            fx.script(script);
            fx.t.step(|w| (e.proc)(w, pc, se, &mut arg, 1));
            fx.rng_args();
            let t = fx.trace();
            assert!(matches!(t[1], Tr::Phys { n: m, .. } if m == n), "{dir}: {t:?}");
        }
    }
}
