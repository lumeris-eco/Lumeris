//! Farmer skill 804: tree knowledge (special drops from tree-type mobs).

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The mob types `TreeInfo` covers.
const TREE_TYPES: [MobType; 2] = [MobType::TREE, MobType::TREE_MATERIAL];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "TreeInfo" `knowledge` addition on the caster; the special-drop check reads it when a mob
/// dies. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "TreeInfo", &TREE_TYPES));
}

#[cfg(test)]
mod tests {
    #[test]
    fn tree_info_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_knowledge(
            804,
            "TreeInfo",
            &super::TREE_TYPES,
        );
    }
}
