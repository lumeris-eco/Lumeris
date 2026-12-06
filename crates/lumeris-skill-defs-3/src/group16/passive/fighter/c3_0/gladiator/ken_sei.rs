//! Gladiator skill 1117: Ken Sei, a marker passive.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// `-14` unless the right hand holds an AXE or SWORD (never consulted for a passive).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if is_equipment_right(w, s, &[ItemType::AXE, ItemType::SWORD]) { 0 } else { -14 }
}

/// Applies the always-active empty passive "KenSei" on `d`; nothing reads it. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, d, arg, "KenSei", true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{check_marker, try_};

    #[test]
    fn ken_sei_trace() {
        check_marker(1117, "KenSei");
    }

    /// Empty right hand → -14.
    #[test]
    fn ken_sei_try_cast_needs_axe_or_sword() {
        assert_eq!(try_(&mut SkillFixture::new(), 1117, 1), -14);
    }
}
