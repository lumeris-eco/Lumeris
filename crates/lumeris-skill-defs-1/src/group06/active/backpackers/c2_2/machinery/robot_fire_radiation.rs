//! Machinery skill: robot fire radiation (fire fan in front of the caster).
//! Registered ids: 2422.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::geom::{calc_pos_hash_code, get_direction, get_xy_diff};
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

use super::robot_amobm::robot;

/// Cell offsets per facing direction (S, SW, W, NW, N, NE, E, SE), in table order.
pub(crate) type Fan = [&'static [(i32, i32)]; 8];

const RANGE: Fan = [
    &[(1, -1), (0, -1), (-1, -1), (2, -2), (1, -2), (0, -2), (-1, -2), (-2, -2)],
    &[(-1, 0), (0, -1), (-2, -2), (-2, -1), (-2, 0)],
    &[(-1, 1), (-1, 0), (-1, -1), (-2, 2), (-2, 1), (-2, 0), (-2, -1), (-2, -2)],
    &[(-1, 0), (0, 1), (-2, 2), (-2, 1), (-2, 0)],
    &[(1, 1), (0, 1), (-1, 1), (2, 2), (1, 2), (0, 2), (-1, 2), (-2, 2)],
    &[(1, 0), (0, 1), (2, 2), (2, 1), (2, 0)],
    &[(1, 1), (1, 0), (1, -1), (2, 2), (2, 1), (2, 0), (2, -1), (2, -2)],
    &[(1, 0), (0, -1), (2, -2), (2, -1), (2, 0)],
];

/// The valid targets within `area` of `s` whose `calc_pos_hash_code` of the x/y difference (radius `r`) is one of
/// the cells of `fan[get_direction(dir)]`. `None` on a direction of 8 or more (the skill ends with no attack).
pub(crate) fn fan_targets(w: &mut World, s: ActorKey, area: i16, r: i32, fan: &Fan) -> Option<Vec<ActorKey>> {
    let (map_id, dir, pos) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.dir, (a.actor.x, a.actor.y)))?;
    let cells = *fan.get(usize::from(get_direction(dir)))?;
    let info = w.maps.get(&map_id)?.info;
    let list = targets(w, s, s, area, false);
    let hit = |k: &ActorKey| {
        w.resolve(*k).is_some_and(|a| {
            let (x, y) = get_xy_diff(info, pos, (a.actor.x, a.actor.y));
            let h = calc_pos_hash_code(x, y, r);
            cells.iter().any(|&(cx, cy)| calc_pos_hash_code(cx, cy, r) == h)
        })
    };
    Some(list.into_iter().filter(hit).collect())
}

/// A robot pet, else -54.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if robot(w, s) { 0 } else { -54 }
}

/// The 5- or 8-cell fan (r 2) in front of the caster takes `physical_attack_2` with Fire, factor `1.85 + 0.2 * lv`.
/// RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.85f32 + 0.2f32 * f32::from(lv);
    let Some(list) = fan_targets(w, s, 200, 2, &RANGE) else { return };
    physical_attack_2(w, s, &list, arg, Element::Fire, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    /// The fixture mob is 1 cell east of the PC: hit facing East (dir 270), missed facing West (dir 90).
    #[test]
    fn robot_fire_radiation_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 270;
        }
        fx.script(PHYS);
        assert_eq!(fx.cast(entry(2422), pc, mob, 1), 0);
        fx.rng_args();
        let t = fx.trace();
        assert_eq!(t[1], Tr::Phys { n: 1, element: Element::Fire as u8, atk_bonus: 2.05, def_type: 0, overload: 2 });
        fx.check_clean("2422");
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 90;
        }
        fx.script([]);
        assert_eq!(fx.cast(entry(2422), pc, mob, 1), 0);
        assert_eq!(fx.trace()[1], Tr::Phys { n: 0, element: Element::Fire as u8, atk_bonus: 2.05, def_type: 0, overload: 2 });
    }

    /// A direction of 8 or more (dir ≥ 360) means no attack at all.
    #[test]
    fn robot_fire_radiation_bad_direction() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 360;
        }
        fx.script([]);
        let mut arg = fx.arg(2422, 1, pc, mob);
        let e = entry(2422);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        assert!(fx.trace().is_empty());
    }

    #[test]
    fn robot_fire_radiation_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2422), fx.pc, fx.mob, 1), -54);
    }
}
