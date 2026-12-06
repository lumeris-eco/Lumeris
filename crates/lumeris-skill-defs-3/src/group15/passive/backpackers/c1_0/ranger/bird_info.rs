//! Ranger skill 806: bird knowledge (special drops from bird-type mobs).

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The mob types `BirdInfo` covers.
const BIRD_TYPES: [MobType; 6] = [
    MobType::BIRD,
    MobType::BIRD_BOSS,
    MobType::BIRD_BOSS_SKILL,
    MobType::BIRD_NOTOUCH,
    MobType::BIRD_SPBOSS_SKILL,
    MobType::BIRD_UNITE,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "BirdInfo" `knowledge` addition on the caster; the special-drop check reads it when a mob
/// dies. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "BirdInfo", &BIRD_TYPES));
}

#[cfg(test)]
mod tests {
    #[test]
    fn bird_info_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_knowledge(
            806,
            "BirdInfo",
            &super::BIRD_TYPES,
        );
    }
}
