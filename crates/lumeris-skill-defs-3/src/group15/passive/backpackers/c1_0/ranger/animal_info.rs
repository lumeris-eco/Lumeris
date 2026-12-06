//! Ranger skill 808: animal knowledge (special drops from animal-type mobs).

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The mob types `AnimalInfo` covers.
pub(crate) const ANIMAL_TYPES: [MobType; 12] = [
    MobType::ANIMAL,
    MobType::ANIMAL_BOMB_SKILL,
    MobType::ANIMAL_BOSS,
    MobType::ANIMAL_BOSS_SKILL,
    MobType::ANIMAL_BOSS_SKILL_NOTPTDROPRANGE,
    MobType::ANIMAL_NOTOUCH,
    MobType::ANIMAL_NOTPTDROPRANGE,
    MobType::ANIMAL_RIDE,
    MobType::ANIMAL_RIDE_BREEDER,
    MobType::ANIMAL_SKILL,
    MobType::ANIMAL_SPBOSS_SKILL,
    MobType::ANIMAL_SPBOSS_SKILL_NOTPTDROPRANGE,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "AnimalInfo" `knowledge` addition on the caster; the special-drop check reads it when a mob
/// dies. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "AnimalInfo", &ANIMAL_TYPES));
}

#[cfg(test)]
mod tests {
    #[test]
    fn animal_info_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_knowledge(
            808,
            "AnimalInfo",
            &super::ANIMAL_TYPES,
        );
    }
}
