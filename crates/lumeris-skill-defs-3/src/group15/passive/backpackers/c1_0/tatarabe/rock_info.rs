//! Tatarabe skill 800: rock knowledge (special drops from rock-type mobs).

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The mob types `RockInfo` covers.
const ROCK_TYPES: [MobType; 14] = [
    MobType::ROCK,
    MobType::ROCK_BOMB_SKILL,
    MobType::ROCK_BOSS_SKILL_NOTPTDROPRANGE,
    MobType::ROCK_BOSS_SKILL_WALL,
    MobType::ROCK_MATERIAL,
    MobType::ROCK_MATERIAL_BOSS_NOTPTDROPRANGE,
    MobType::ROCK_MATERIAL_BOSS_SKILL_NOTPTDROPRANGE,
    MobType::ROCK_MATERIAL_EAST_NOTOUCH,
    MobType::ROCK_MATERIAL_NORTH_NOTOUCH,
    MobType::ROCK_MATERIAL_SKILL,
    MobType::ROCK_MATERIAL_SOUTH_NOTOUCH,
    MobType::ROCK_MATERIAL_WEST_NOTOUCH,
    MobType::ROCK_NOTPTDROPRANGE,
    MobType::ROCK_SKILL,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "RockInfo" `knowledge` addition on the caster; the special-drop check reads it when a mob
/// dies. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "RockInfo", &ROCK_TYPES));
}

#[cfg(test)]
mod tests {
    #[test]
    fn rock_info_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_knowledge(
            800,
            "RockInfo",
            &super::ROCK_TYPES,
        );
    }
}
