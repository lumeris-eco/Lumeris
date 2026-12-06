//! Shaman skill 3032: Cold Blast, a Water blast around the target.
//! Registered ids: 3032.
//!
//! Also the shared blast body of the Cold, Earth, Fire, Lightning, Shadow and Energy blasts.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Water blast around `d`. RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    blast(w, s, d, arg, lv, Element::Water, &BLAST);
}

/// `[1.1, 1.8, 2.5, 3.3, 4.0]` by level 1..5 of the Shaman and Warlock blasts (any other level is 0).
pub(crate) const BLAST: [f32; 5] = [1.1, 1.8, 2.5, 3.3, 4.0];

/// The blast body: the valid targets of `area::targets(d, 100)`, then one magic attack on the list with
/// `factor / list.len()`; an empty list returns at once (the infinite factor is never used).
/// RNG: [`magic_attack_6` draws].
pub(crate) fn blast(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, element: Element, table: &[f32; 5]) {
    let factor = usize::from(lv).checked_sub(1).and_then(|i| table.get(i)).copied().unwrap_or(0.0);
    let affected = area::targets(w, s, d, 100, true);
    magic_attack_6(w, s, &affected, arg, element, factor / affected.len() as f32);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    /// lv 2 with two targets: factor 1.8 / 2 each.
    #[test]
    fn cold_blast_lv2_two_targets() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        mob_at(&mut fx, 10150, 10100);
        fx.script([MAG, MAG].concat());
        assert_eq!(cast(&mut fx, 3032, pc, mob, 2).0, 0);
        assert_eq!(fx.rng_args().len(), 4);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Magic { n: 2, element: Element::Water as u8, k: 1.8f32 / 2.0 }), "{tr:?}");
        fx.check_clean("3032");
    }

    /// No valid target (a lone mob on itself): the empty magic attack returns at once (no draw).
    #[test]
    fn cold_blast_no_target() {
        let mut fx = SkillFixture::new();
        let far = mob_at(&mut fx, 20050, 20050);
        fx.script([]);
        proc_only(&mut fx, 3032, far, far, 1);
        assert!(fx.rng_args().is_empty());
    }
}
