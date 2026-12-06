//! Machinery skill: machine knowledge (special drops from machine-type mobs).
//! Registered ids: 809.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The 12 MACHINE mob types used by `machine_info` and the machine-type passives, in table order.
pub(crate) const MACHINE_TYPES: [MobType; 12] = [
    MobType::MACHINE,
    MobType::MACHINE_BOSS,
    MobType::MACHINE_BOSS_CHAMP,
    MobType::MACHINE_BOSS_SKILL,
    MobType::MACHINE_MATERIAL,
    MobType::MACHINE_NOTOUCH,
    MobType::MACHINE_NOTPTDROPRANGE,
    MobType::MACHINE_RIDE,
    MobType::MACHINE_RIDE_ROBOT,
    MobType::MACHINE_SKILL,
    MobType::MACHINE_SKILL_BOSS,
    MobType::MACHINE_SMARK_BOSS_SKILL_HETERODOXY_NONBLAST,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "MachineInfo" `knowledge` addition with `MACHINE_TYPES` on the caster; the special-drop check reads
/// it when a mob dies. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = knowledge(arg.skill.clone(), "MachineInfo", &MACHINE_TYPES);
    additions::apply(w, s, b);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::KnowledgeBeh;

    use super::*;

    #[test]
    fn machine_info_trace() {
        crate::group06::active::backpackers::c2_2::gambler::blackleg::tests::check_marker(809, "MachineInfo");
        let mut fx = lumeris_skill::testkit::SkillFixture::new();
        let e = crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry(809);
        fx.cast(e, fx.pc, fx.pc, 1);
        let types = additions::get(&fx.t.w, fx.pc, "MachineInfo").and_then(|b| b.behavior::<KnowledgeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(types, Some(MACHINE_TYPES.to_vec()));
    }
}
