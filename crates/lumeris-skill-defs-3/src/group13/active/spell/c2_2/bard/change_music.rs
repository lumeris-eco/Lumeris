//! Change Music (Bard): a skill with no effect; also the strings check shared by the Bard skills.
//! Registered ids: 2306.

use lumeris_db::item::{ContainerType, ItemType};
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::prelude::*;

/// The strings check of every Bard skill but Shout: 0 with a STRINGS right hand or anything in RIGHT_HAND2, else
/// -5. A non-PC passes `is_equipment_right`.
pub(crate) fn strings(w: &World, s: ActorKey) -> i32 {
    let rh2 = w.pc(s).is_ok_and(|p| !p.inventory.get_container(ContainerType::RightHand2).is_empty());
    if is_equipment_right(w, s, &[ItemType::STRINGS]) || rh2 { 0 } else { -5 }
}

/// Needs strings (see `strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// Does nothing. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// Bare hands: -5; an item in RIGHT_HAND2: 0, nothing happens.
    #[test]
    fn change_music_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2306, pc, pc, 1).0, -5);
        give_strings(&mut fx);
        assert_eq!(cast(&mut fx, 2306, pc, pc, 1).0, 0);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
