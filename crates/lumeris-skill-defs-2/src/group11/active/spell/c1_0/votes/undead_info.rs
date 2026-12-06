//! Vates skill Undead Info: knowledge of the undead mob types.
//! Registered ids: 803.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{
    self,
    concrete::{default_passive_skill, knowledge},
};
use lumeris_skill::prelude::*;

const UNDEAD_TYPES: [MobType; 9] = [
    MobType::UNDEAD,
    MobType::UNDEAD_BOSS,
    MobType::UNDEAD_BOSS_BOMB_SKILL,
    MobType::UNDEAD_BOSS_CHAMP_BOMB_SKILL_NOTPTDROPRANGE,
    MobType::UNDEAD_BOSS_SKILL,
    MobType::UNDEAD_BOSS_SKILL_CHAMP,
    MobType::UNDEAD_BOSS_SKILL_NOTPTDROPRANGE,
    MobType::UNDEAD_NOTOUCH,
    MobType::UNDEAD_SKILL,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the `"Seals"` passive marker (which turns `seals` on), then `knowledge("UndeadInfo", undead types)`.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, default_passive_skill(arg.skill.clone(), "Seals", true));
    additions::apply(w, s, knowledge(arg.skill.clone(), "UndeadInfo", &UNDEAD_TYPES));
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn undead_info_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 803, pc, pc, 1).0, 0);
        assert!(additions::has(&fx.t.w, pc, "Seals"));
        assert!(additions::has(&fx.t.w, pc, "UndeadInfo"));
    }
}
