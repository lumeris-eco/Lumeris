//! Element I Info: knowledge of element-type mobs, used for special drops.
//! Registered ids: 802.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The ELEMENT mob types of "ElementIInfo"; the order is kept.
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

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `knowledge(s, "ElementIInfo", ELEMENT…)` on the caster; the mob drop code reads it for special drops. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "ElementIInfo", &TYPES));
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::KnowledgeBeh;

    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    #[test]
    fn element_i_info_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 802, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ElementIInfo".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        let t = additions::get(&fx.t.w, pc, "ElementIInfo").and_then(|b| b.behavior::<KnowledgeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(t, Some(TYPES.to_vec()));
        fx.check_clean("802");
    }
}
