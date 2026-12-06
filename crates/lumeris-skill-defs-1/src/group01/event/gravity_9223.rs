//! Event skill 9223: gravity (push back plus physical damage).
//! Registered ids: 9223.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::geom::{calc_pos_hash_code, get_xy_diff};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, push_back};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// The 12 diamond cells around the caster, compared through `calc_pos_hash_code(dx, dy, 2)`.
const CELLS: [(i32, i32); 12] = [(1, 0), (2, 0), (-1, 0), (-2, 0), (1, 1), (0, 1), (-1, 1), (0, 2), (1, -1), (0, -1), (-1, -1), (0, -2)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Level is forced to 5 (factor 4.5); each valid target within 200 whose cell offset is in the diamond is listed and
/// pushed back 4, then `physical_attack_2(s, list, Neutral, 4.5)`.
/// RNG: [`push_back` draws per target], then [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(sa) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&sa.0).map(|m| m.info) else { return };
    let mut list = Vec::new();
    for act in area::area(w, s, 200, false) {
        if !check_valid_attack_target(w, s, act) {
            continue;
        }
        let Some(d) = w.resolve(act).map(|a| (a.actor.x, a.actor.y)) else { continue };
        let (dx, dy) = get_xy_diff(info, (sa.1, sa.2), d);
        let h = calc_pos_hash_code(dx, dy, 2);
        if CELLS.iter().any(|&(x, y)| calc_pos_hash_code(x, y, 2) == h) {
            list.push(act);
            push_back(w, s, act, 4);
        }
    }
    physical_attack_2(w, s, &list, arg, Element::Neutral, 2.0f32 + 0.5f32 * 5f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// The mob one cell east is in the diamond: pushed back (no draw), then hit at 4.5.
    #[test]
    fn gravity_trace() {
        let mut fx = SkillFixture::new();
        fx.script([6, 10, 40, 17, 0, 6000]);
        let e = ROWS.iter().find(|e| e.id == 9223).expect("9223 registered");
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(e, pc, mob, 1), 0);
        assert_eq!(fx.rng_args().len(), 6);
        assert_eq!(fx.trace(), [Tr::PushBack { n: 4 }, Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 4.5, def_type: 0, overload: 2 }]);
    }
}
