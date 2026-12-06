//! Elementaler skill 2209: Element Analysis, analyses an elemental mob.
//! Registered ids: 2209.

use lumeris_db::mob::MobType;
use lumeris_skill::prelude::*;

use super::super::druid::undead_analysis::{analyse, mob_of};

const TYPES: [MobType; 8] = [
    MobType::ELEMENT,
    MobType::ELEMENT_BOSS_SKILL,
    MobType::ELEMENT_MATERIAL_NOTOUCH_SKILL,
    MobType::ELEMENT_NOTOUCH,
    MobType::ELEMENT_NOTOUCH_SKILL,
    MobType::ELEMENT_NOTPTDROPRANGE,
    MobType::ELEMENT_SKILL,
    MobType::ELEMENT_SKILL_BOSS,
];

/// 0 on an element-type mob, else -4.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    mob_of(w, d, &TYPES)
}

/// `analyse(d)`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    analyse(w, d, arg);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;

    use super::super::super::druid::undead_analysis::tests::analysis_case;

    #[test]
    fn element_analysis_trace() {
        analysis_case(2209, MobType::ELEMENT_NOTPTDROPRANGE);
    }
}
