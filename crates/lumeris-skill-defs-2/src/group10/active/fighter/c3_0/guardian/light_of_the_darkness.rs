//! Guardian skill 2537: Light of the Darkness, a line attack along the path to the target cell.
//! Registered ids: 2537.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::path::find_path;
use lumeris_skill::prelude::*;

const FACTORS: [f32; 5] = [0.0, 33.0, 20.0, 38.0, 25.0];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The path from the caster's cell to the cast cell, extended by one step past the end (byte wrap kept).
fn extended_path(from: (u8, u8), mut path: Vec<(u8, u8)>) -> Vec<(u8, u8)> {
    let prev = match path.len() {
        0 => return path,
        1 => from,
        n => path[n - 2],
    };
    let last = path[path.len() - 1];
    let step = |l: u8, p: u8| cast_u8(2 * i32::from(l) - i32::from(p)); // last + (last - prev), wrapped to u8
    path.push((step(last.0, prev.0), step(last.1, prev.1)));
    path
}

/// Walks `find_path` from the caster to `(arg.x, arg.y)` plus one extra node; every node's `area_xy(node, 100)`
/// adds its valid, not-dead targets (duplicates kept); then one physical attack on the list with `FACTORS[lv]`,
/// Holy at odd lv, Dark at even. RNG: [`physical_attack_2` draws] per list entry.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level above 4 is past the table and does nothing
    let Some(&factor) = FACTORS.get(usize::from(lv)) else { return };
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let from = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
    let path = extended_path(from, find_path(info, from, (arg.x, arg.y)));
    let mut affected = Vec::new();
    for (nx, ny) in path {
        let (px, py) = (pos_x8to16(nx, info.width), pos_y8to16(ny, info.height));
        for i in area::area_xy(w, map_id, px, py, 100, true) {
            if check_valid_attack_target(w, s, i) && !w.resolve(i).is_some_and(|a| a.actor.buff.test(BuffFlag::Dead)) {
                affected.push(i);
            }
        }
    }
    let e = if lv % 2 == 1 { Element::Holy } else { Element::Dark };
    physical_attack_2(w, s, &affected, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::with_level;

    #[test]
    fn light_of_the_darkness_path_extension() {
        assert_eq!(extended_path((5, 5), vec![(6, 5), (7, 5)]), [(6, 5), (7, 5), (8, 5)]);
        assert_eq!(extended_path((5, 5), vec![(6, 6)]), [(6, 6), (7, 7)]);
        assert_eq!(extended_path((1, 1), vec![(0, 0)]), [(0, 0), (255, 255)], "byte wrap");
        assert!(extended_path((1, 1), Vec::new()).is_empty());
    }

    /// lv 1 towards the mob's cell: the mob is hit once per node within 100 (duplicates kept), Holy, k 33.
    #[test]
    fn light_of_the_darkness_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let info = fx.t.w.actor(mob).ok().and_then(|a| fx.t.w.maps.get(&a.map_id)).map(|m| m.info).expect("map");
        let (mx, my) = fx.t.w.actor(mob).map(|a| (a.x, a.y)).expect("mob");
        let mut arg = with_level(&fx, 2537, 1, pc, mob);
        arg.x = pos_x16to8(mx, info.width);
        arg.y = pos_y16to8(my, info.height);
        // path [mob cell, one past it]: the mob is within 100 of both nodes → hit twice
        fx.script([6, 10, 40, 17, 0, 6, 10, 40, 17, 50, 0, 6000]);
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 1));
        let tr = fx.trace();
        let Some(Tr::Phys { n, element, atk_bonus, .. }) = tr.last() else { panic!("no Phys: {tr:?}") };
        assert_eq!((*element, *atk_bonus), (Element::Holy as u8, 33.0));
        assert_eq!(*n, 2);
        fx.rng_args();
    }
}
