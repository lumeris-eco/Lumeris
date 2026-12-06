//! Ranger skill 805: insect knowledge (special drops from insect-type mobs).

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The mob types `InsectInfo` covers.
const INSECT_TYPES: [MobType; 9] = [
    MobType::INSECT,
    MobType::INSECT_BOSS,
    MobType::INSECT_BOSS_NOTPTDROPRANGE,
    MobType::INSECT_BOSS_SKILL,
    MobType::INSECT_NOTOUCH,
    MobType::INSECT_NOTPTDROPRANGE,
    MobType::INSECT_RIDE,
    MobType::INSECT_SKILL,
    MobType::INSECT_UNITE,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "InsectInfo" `knowledge` addition on the caster; the special-drop check reads it when a mob
/// dies. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "InsectInfo", &INSECT_TYPES));
}

#[cfg(test)]
mod tests {
    #[test]
    fn insect_info_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_knowledge(
            805,
            "InsectInfo",
            &super::INSECT_TYPES,
        );
    }
}
