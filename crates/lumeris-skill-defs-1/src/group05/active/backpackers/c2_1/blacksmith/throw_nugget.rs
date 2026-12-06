//! Blacksmith skill 2388: hurls a nugget for a physical hit.
//! Registered ids: 2388.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, count_item, take_item};
use lumeris_skill::prelude::*;

const ITEMS: [u32; 6] = [0, 10015708, 10015700, 10015600, 10015800, 10015707];

/// `d` must be a valid attack target (`check_valid_attack_target`), else -14; a PC without the level's nugget → -2.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    if !d.is_some_and(|d| check_valid_attack_target(w, s, d)) {
        return -14;
    }
    if w.pc(s).is_err() {
        return 0;
    }
    // a missing skill or a level past the table is refused as "no item"
    let Some(&item) = arg.skill.as_ref().and_then(|k| ITEMS.get(usize::from(k.level))) else { return -2 };
    if count_item(w, s, item) > 0 { 0 } else { -2 }
}

/// If the PC still has the nugget: takes one, then `physical_attack_1(d, 1.0+1.0*lv)`.
/// RNG: [`physical_attack_1` draws] (none without the item).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 1.0f32 * f32::from(lv);
    // a level above 5 has no nugget entry: nothing happens
    let Some(&item) = ITEMS.get(usize::from(lv)) else { return };
    // only a PC caster uses a nugget
    if w.pc(s).is_err() {
        return;
    }
    if count_item(w, s, item) > 0 {
        take_item(w, s, item, 1);
        let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
        physical_attack_1(w, s, d, arg, element, factor);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// Without the nugget: `try_cast` -2, and a `proc` (as after a lost item) does nothing.
    #[test]
    fn throw_nugget_without_item() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2388, pc, mob, 1).0, -2);
        proc(&mut fx, 2388, pc, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
        fx.check_clean("2388 lv1");
    }

    /// An invalid target answers -14 before the item check.
    #[test]
    fn throw_nugget_try_cast_invalid_target() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2388, pc, pc, 1).0, -14);
    }
}
