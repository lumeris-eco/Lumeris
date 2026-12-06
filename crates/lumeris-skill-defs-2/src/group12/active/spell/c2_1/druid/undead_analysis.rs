//! Druid skill 2210: Undead Analysis, analyses an undead mob.
//! Registered ids: 2210.
//!
//! Also holds `mob_of` and `analyse`, shared with Element Analysis.

use lumeris_db::global::ActorType;
use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::skill_util::check_mob_type_any;
use lumeris_skill::prelude::*;

const TYPES: [MobType; 9] = [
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

/// 0 when `d` is a mob whose type is one of `types`, else -4.
// no target, or a mob without base data, gives -4
pub(crate) fn mob_of(w: &World, d: Option<ActorKey>, types: &[MobType]) -> i32 {
    let a = d.and_then(|d| w.resolve(d)).map(|x| &x.actor);
    if a.is_some_and(|a| a.actor_type() == ActorType::Mob) && check_mob_type_any(a, types) { 0 } else { -4 }
}

/// Permanent "Analysis" on `d` (no end time). RNG: none.
pub(crate) fn analyse(w: &mut World, d: ActorKey, arg: &SkillArg) {
    additions::apply(w, d, concrete::analysis_permanent(arg.skill.clone()));
}

/// 0 on an undead-type mob, else -4.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    mob_of(w, d, &TYPES)
}

/// `analyse(d)`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    analyse(w, d, arg);
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    pub(crate) fn set_type(fx: &mut SkillFixture, t: MobType) {
        let mob = fx.mob;
        if let Some(m) = fx.t.w.resolve_mut(mob).and_then(|a| a.actor.as_mob_mut()) {
            m.base_data = Some(Arc::new(lumeris_db::mob::MobData { mob_type: t, ..Default::default() }));
        }
    }

    /// `try_cast`: -4 on a typeless mob, the PC, no target; 0 on the matching type; then the trace.
    pub(crate) fn analysis_case(id: u32, t: MobType) {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, id, 1, pc, Some(mob)), -4);
        assert_eq!(tc(&mut fx, id, 1, pc, Some(pc)), -4);
        assert_eq!(tc(&mut fx, id, 1, pc, None), -4);
        set_type(&mut fx, t);
        assert_eq!(tc(&mut fx, id, 1, pc, Some(mob)), 0);
        fx.script([]);
        run(&mut fx, id, 1, pc, mob);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [apply("Analysis", mob, i32::MAX)]);
    }

    #[test]
    fn undead_analysis_trace() {
        analysis_case(2210, MobType::UNDEAD_BOSS_SKILL);
    }
}
