//! Explorer skill 2215: animal analysis on an animal-type mob.
//! Registered ids: 2215.

use lumeris_db::global::ActorType;
use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete::analysis_permanent};
use lumeris_map_core::combat::skill_util::check_mob_type_any;
use lumeris_skill::prelude::*;

const TYPES: [MobType; 12] = [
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

/// Needs a MOB of one of the listed types, else -4.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let mob = d.and_then(|d| w.resolve(d)).map(|m| &m.actor).filter(|a| a.actor_type() == ActorType::Mob);
    if check_mob_type_any(mob, &TYPES) { 0 } else { -4 }
}

/// Applies the permanent "Analysis" addition (`analysis_permanent`) to `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, d, analysis_permanent(arg.skill.clone()));
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    fn set_type(fx: &mut SkillFixture, t: MobType) {
        let mob = fx.mob;
        if let Some(m) = fx.t.w.actor_mut(mob).ok().and_then(|a| a.as_mob_mut()) {
            m.base_data = Some(Arc::new(lumeris_db::mob::MobData { mob_type: t, ..Default::default() }));
        }
    }

    /// A listed type: `try_cast` 0, Analysis (`i32::MAX`) on the mob; no draw.
    #[test]
    fn animal_analysis_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        set_type(&mut fx, MobType::ANIMAL);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2215, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [apply("Analysis", mob, i32::MAX)]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2215");
    }

    /// Another type, or a non-mob target: -4.
    #[test]
    fn animal_analysis_try_cast_wrong_type() {
        let mut fx = SkillFixture::new();
        set_type(&mut fx, MobType::MACHINE);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2215, pc, mob, 1).0, -4);
        assert_eq!(cast(&mut fx, 2215, pc, pc, 1).0, -4);
    }
}
