//! Insect avoid up (Explorer passive): an inert some-type avoid-up marker for insect mobs.
//! Registered ids: 414.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::concrete::some_type_avo_up;
use lumeris_skill::kit::common::some_type;
use lumeris_skill::prelude::*;

/// The insect mob types shared by the insect passives, in table order.
pub(crate) const INSECT_TYPES: [MobType; 9] = [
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

/// Applies `some_type_avo_up(d, "InsAvoUp")` with the insect types at `[_, 3, 6, 9, 12, 15][lv]`.
/// No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    some_type(w, d, lv, &INSECT_TYPES, some_type_avo_up(arg.skill.clone(), "InsAvoUp"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ins_avo_up_lv4_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_some_type(414, "InsAvoUp", &INSECT_TYPES);
    }
}
