//! Human Info (Trader passive): knowledge of human mobs, enabling their knowledge drops.
//! Registered ids: 811.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The 12 human mob types of the human knowledge and human avoid-up passives, in table order.
pub(crate) const HUMAN_TYPES: [MobType; 12] = [
    MobType::HUMAN,
    MobType::HUMAN_BOSS,
    MobType::HUMAN_BOSS_CHAMP,
    MobType::HUMAN_BOSS_SKILL,
    MobType::HUMAN_CHAMP,
    MobType::HUMAN_NOTOUCH,
    MobType::HUMAN_RIDE,
    MobType::HUMAN_SKILL,
    MobType::HUMAN_SKILL_BOSS_CHAMP,
    MobType::HUMAN_SKILL_CHAMP,
    MobType::HUMAN_SMARK_BOSS_HETERODOXY,
    MobType::HUMAN_SMARK_HETERODOXY,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `knowledge("HumanInfo", HUMAN_TYPES)` on the caster; it enables the special knowledge drops of human
/// mobs. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "HumanInfo", &HUMAN_TYPES));
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::KnowledgeBeh;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::traced;

    #[test]
    fn human_info_trace() {
        let mut fx = SkillFixture::new();
        traced(&mut fx, 811, 1, "HumanInfo", true);
        let types = additions::get(&fx.t.w, fx.pc, "HumanInfo").and_then(|b| b.behavior::<KnowledgeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(types, Some(HUMAN_TYPES.to_vec()));
    }
}
