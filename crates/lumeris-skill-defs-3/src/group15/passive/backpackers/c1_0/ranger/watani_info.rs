//! Ranger skill 812: water-animal knowledge (special drops from water-animal mobs).

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The mob types `WataniInfo` covers.
pub(crate) const WATER_TYPES: [MobType; 7] = [
    MobType::WATER_ANIMAL,
    MobType::WATER_ANIMAL_BOSS,
    MobType::WATER_ANIMAL_BOSS_SKILL,
    MobType::WATER_ANIMAL_LVDIFF,
    MobType::WATER_ANIMAL_NOTOUCH,
    MobType::WATER_ANIMAL_RIDE,
    MobType::WATER_ANIMAL_SKILL,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "WataniInfo" `knowledge` addition on the caster; the special-drop check reads it when a mob
/// dies. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "WataniInfo", &WATER_TYPES));
}

#[cfg(test)]
mod tests {
    #[test]
    fn watani_info_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_knowledge(
            812,
            "WataniInfo",
            &super::WATER_TYPES,
        );
    }
}
