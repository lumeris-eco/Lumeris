//! Magani Analysis (Sorcerer): permanently analyses a magic creature.
//! Registered ids: 2208.

use lumeris_db::global::ActorType;
use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::analysis_permanent};
use lumeris_map_core::combat::skill_util::check_mob_type_any;
use lumeris_skill::prelude::*;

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

/// 0 for a MOB of the listed types, else -4.
// a missing target also gives -4
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let mob = d.and_then(|d| w.resolve(d)).map(|m| &m.actor).filter(|a| a.actor_type() == ActorType::Mob);
    if check_mob_type_any(mob, &TYPES) { 0 } else { -4 }
}

/// Applies a permanent "Analysis" to `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, d, analysis_permanent(arg.skill.clone()));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// A magic creature: `try_cast` 0, "Analysis" (`i32::MAX` ms) on the mob; no draw.
    #[test]
    fn magani_analysis_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        mob_type(&mut fx, mob, MobType::MAGIC_CREATURE_RIDE);
        assert_eq!(cast(&mut fx, 2208, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [apply("Analysis", mob, i32::MAX)]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2208");
    }

    /// Another type or a non-mob: -4.
    #[test]
    fn magani_analysis_try_cast_wrong_type() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        mob_type(&mut fx, mob, MobType::MAGIC_CREATURE_BOMB_SKILL);
        assert_eq!(cast(&mut fx, 2208, pc, mob, 1).0, -4);
        assert_eq!(cast(&mut fx, 2208, pc, pc, 1).0, -4);
    }

    /// A missing target answers -4.
    #[test]
    fn magani_analysis_null_target() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut a = arg(&fx, 2208, 1, pc, pc);
        assert_eq!(try_cast(&mut fx.t.w, pc, None, &mut a), -4);
    }
}
