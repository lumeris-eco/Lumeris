//! Elementaler skill 3261: Chain Lightning, wind damage along the line from the caster to the cast cell.
//! Registered ids: 3261.

use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::path::find_path;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The cell path from the caster to the cast cell plus one extrapolated cell; the valid targets within 50 of every
/// node are appended in order (an actor near two nodes is hit twice), then `magic_attack_6(list, Wind, 2.5)`.
/// RNG: [magic attack draws].
// intentional: the wind-skill level tiers can never pass their first test, so the factor is 1.0 * 2.5 whatever the
// levels (the unused level sum is not computed)
// a non-PC caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let from = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
    let mut path = find_path(info, from, (arg.x, arg.y));
    let prev = match path.len() {
        0 => None,
        1 => Some(from),
        n => Some(path[n - 2]),
    };
    if let (Some(&last), Some(prev)) = (path.last(), prev) {
        let next = |l: u8, p: u8| cast_u8(2 * i32::from(l) - i32::from(p));
        path.push((next(last.0, prev.0), next(last.1, prev.1)));
    }
    let mut affected = Vec::new();
    for (cx, cy) in path {
        affected.extend(area::targets_xy(w, s, pos_x8to16(cx, info.width), pos_y8to16(cy, info.height), 50));
    }
    magic_attack_6(w, s, &affected, arg, Element::Wind, 1.0f32 * 2.5f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// From the PC to the mob's cell: path [mob cell] + the cell past it; the mob is hit once at k 2.5.
    #[test]
    fn chain_lightning_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3261, 1, pc, Some(mob)), 0);
        fx.script(MAG);
        let a = run_at(&mut fx, 3261, 1, pc, mob, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Wind, 2.5)]);
        assert_eq!(a.affected_actors, [mob]);
    }

    /// A mob caster does nothing.
    #[test]
    fn chain_lightning_non_pc_caster_fix() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        run_at(&mut fx, 3261, 1, mob, pc, pc);
        assert!(fx.trace().is_empty());
    }

    /// intentional: learned wind skills (total level 25) leave the factor at 2.5.
    #[test]
    fn chain_lightning_tier_factor() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        for id in [3028, 3025, 3019, 3018, 3020] {
            let k = skill(id, 5).map(|mut k| {
                std::sync::Arc::make_mut(&mut k.data).lv = 5;
                k
            });
            if let Some(k) = k {
                fx.t.w.pc_mut(pc).expect("pc").skills.insert(id, k);
            }
        }
        fx.script(MAG);
        run_at(&mut fx, 3261, 1, pc, mob, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Wind, 2.5)]);
    }
}
