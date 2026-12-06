//! Ranger skill 816: treasure knowledge (special drops from treasure-box mobs).

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The mob types `TreasureInfo` covers.
const TREASURE_TYPES: [MobType; 2] = [MobType::TREASURE_BOX, MobType::TREASURE_BOX_MATERIAL];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "TreasureInfo" `knowledge` addition on the caster; the special-drop check reads it when a mob
/// dies. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "TreasureInfo", &TREASURE_TYPES));
}

#[cfg(test)]
mod tests {
    #[test]
    fn treasure_info_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_knowledge(
            816,
            "TreasureInfo",
            &super::TREASURE_TYPES,
        );
    }
}
