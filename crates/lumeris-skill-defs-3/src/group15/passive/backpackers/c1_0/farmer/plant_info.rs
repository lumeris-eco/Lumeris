//! Farmer skill 807: plant knowledge (special drops from plant-type mobs).

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The mob types `PlantInfo` covers.
pub(crate) const PLANT_TYPES: [MobType; 22] = [
    MobType::PLANT,
    MobType::PLANT_BOSS,
    MobType::PLANT_BOSS_SKILL,
    MobType::PLANT_BOSS_SKILL_NOTPTDROPRANGE,
    MobType::PLANT_MARK,
    MobType::PLANT_MATERIAL,
    MobType::PLANT_MATERIAL_BOSS_MARK,
    MobType::PLANT_MATERIAL_EAST,
    MobType::PLANT_MATERIAL_EAST_BOSS_SKILL_WALL,
    MobType::PLANT_MATERIAL_HETERODOXY,
    MobType::PLANT_MATERIAL_NORTH,
    MobType::PLANT_MATERIAL_NORTH_BOSS_SKILL_WALL,
    MobType::PLANT_MATERIAL_NOTPTDROPRANGE,
    MobType::PLANT_MATERIAL_SKILL,
    MobType::PLANT_MATERIAL_SOUTH,
    MobType::PLANT_MATERIAL_SOUTH_BOSS_SKILL_WALL,
    MobType::PLANT_MATERIAL_WEST,
    MobType::PLANT_MATERIAL_WEST_BOSS_SKILL_WALL,
    MobType::PLANT_NOTOUCH,
    MobType::PLANT_NOTPTDROPRANGE,
    MobType::PLANT_SKILL,
    MobType::PLANT_UNITE,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "PlantInfo" `knowledge` addition on the caster; the special-drop check reads it when a mob
/// dies. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "PlantInfo", &PLANT_TYPES));
}

#[cfg(test)]
mod tests {
    #[test]
    fn plant_info_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_knowledge(
            807,
            "PlantInfo",
            &super::PLANT_TYPES,
        );
    }
}
