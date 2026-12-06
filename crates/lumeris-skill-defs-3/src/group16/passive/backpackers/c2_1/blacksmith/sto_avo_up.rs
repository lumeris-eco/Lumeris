//! Stone avoid up (Blacksmith passive): an inert some-type avoid-up marker for rock mobs.
//! Registered ids: 411.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::concrete::some_type_avo_up;
use lumeris_skill::kit::common::some_type;
use lumeris_skill::prelude::*;

/// The rock mob types shared by the stone passives, in table order.
pub(crate) const ROCK_TYPES: [MobType; 6] = [
    MobType::ROCK,
    MobType::ROCK_BOSS_SKILL_NOTPTDROPRANGE,
    MobType::ROCK_MATERIAL,
    MobType::ROCK_MATERIAL_NORTH_NOTOUCH,
    MobType::ROCK_MATERIAL_SKILL,
    MobType::ROCK_MATERIAL_SOUTH_NOTOUCH,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `some_type_avo_up(d, "StoAvoUp")` with the rock types at `[_, 3, 6, 9, 12, 15][lv]`.
/// No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    some_type(w, d, lv, &ROCK_TYPES, some_type_avo_up(arg.skill.clone(), "StoAvoUp"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sto_avo_up_lv4_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_some_type(411, "StoAvoUp", &ROCK_TYPES);
    }
}
