//! Ma Ga Ni Info: knowledge of magic-creature mobs.
//! Registered ids: 801.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::knowledge};
use lumeris_skill::prelude::*;

/// The MAGIC_CREATURE mob types of "MaGaNiInfo"; the order is kept.
const TYPES: [MobType; 10] = [
    MobType::MAGIC_CREATURE,
    MobType::MAGIC_CREATURE_BOSS,
    MobType::MAGIC_CREATURE_BOSS_SKILL,
    MobType::MAGIC_CREATURE_BOSS_SKILL_NOTPTDROPRANGE,
    MobType::MAGIC_CREATURE_LVDIFF,
    MobType::MAGIC_CREATURE_MATERIAL,
    MobType::MAGIC_CREATURE_NOTOUCH,
    MobType::MAGIC_CREATURE_NOTPTDROPRANGE,
    MobType::MAGIC_CREATURE_RIDE,
    MobType::MAGIC_CREATURE_SKILL,
];

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `knowledge(s, "MaGaNiInfo", MAGIC_CREATURE…)` on the caster.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, knowledge(arg.skill.clone(), "MaGaNiInfo", &TYPES));
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::KnowledgeBeh;

    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    #[test]
    fn ma_ga_ni_info_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 801, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MaGaNiInfo".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        let t = additions::get(&fx.t.w, pc, "MaGaNiInfo").and_then(|b| b.behavior::<KnowledgeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(t, Some(TYPES.to_vec()));
        fx.check_clean("801");
    }
}
