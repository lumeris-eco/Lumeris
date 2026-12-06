//! Monster skill Water Storm: water magic on an area around the cast cell.
//! Registered ids: 7534.
//!
//! Also holds the ground-storm body that skill 7535 shares.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area::{ground, targets_xy};
use lumeris_skill::prelude::*;

/// `magic_attack_6` with element `e`, factor 1.15, on the valid targets in the box ±300 around the cast cell
/// (invisible actors included, nothing excluded). No skill actor is placed. RNG: the magic attack draws.
pub(crate) fn storm(w: &mut World, s: ActorKey, arg: &mut SkillArg, e: Element) {
    let Some((x, y)) = ground(w, s, arg) else { return };
    let list = targets_xy(w, s, x, y, 300);
    magic_attack_6(w, s, &list, arg, e, 1.15);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `storm` with Water. RNG: only the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    storm(w, s, arg, Element::Water);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{entry, skill};

    /// Mob casts on the PC's cell: the box holds the PC and the partner (the caster is no valid target).
    pub(crate) fn storm_case(id: u32, e: Element) {
        let mut fx = SkillFixture::new();
        fx.script([0, 0]);
        let (pc, mob) = (fx.pc, fx.mob);
        let info = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.info).expect("fixture map");
        let mut arg = fx.arg(id, 1, mob, pc);
        arg.skill = skill(id, 1);
        (arg.x, arg.y) = (pos_x16to8(PC_POS.0, info.width), pos_y16to8(PC_POS.1, info.height));
        let p = entry(id).proc;
        fx.t.step(|w| p(w, mob, pc, &mut arg, 1));
        let tr: Vec<_> = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. } | Tr::Remove { .. })).collect();
        assert_eq!(tr, [Tr::Magic { n: 2, element: e as u8, k: 1.15 }]);
        assert!(arg.affected_actors.contains(&pc) && arg.affected_actors.contains(&fx.partner));
        assert_eq!(fx.rng_args(), [(0, 0), (0, 0)]);
        fx.check_clean(&id.to_string());
    }

    #[test]
    fn water_storm_trace() {
        storm_case(7534, Element::Water);
    }
}
