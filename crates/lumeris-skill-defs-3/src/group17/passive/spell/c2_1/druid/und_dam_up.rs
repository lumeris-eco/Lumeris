//! UndDamUp: passive damage bonus against undead mob types.
//! Registered ids: 509.
//!
//! Also holds the undead table and body shared by UndAvoUp and UndHitUp.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, Buff, concrete::SomeTypeBeh, concrete::some_type_dam_up};
use lumeris_skill::prelude::*;

const VALUES: [u16; 6] = [0, 3, 6, 9, 12, 15];

/// The undead mob types of the Und*Up passives, in the order they are added to the buff.
pub(crate) const UNDEAD_TYPES: [MobType; 9] = [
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

/// The Und*Up body: `v = VALUES[level]`, `add_mob_type(t, v)` for each undead type, then the buff is applied to `d`.
/// intentional: nothing in combat reads `mob_types`, so the buff is a marker and the advertised bonus does nothing.
pub(crate) fn und(w: &mut World, d: ActorKey, lv: u8, mut b: Buff) {
    // a level above 5 is clamped to the last table entry instead of indexing past it
    let v = VALUES[usize::from(lv).min(VALUES.len() - 1)];
    if let Some(beh) = b.behavior_mut::<SomeTypeBeh>() {
        for t in UNDEAD_TYPES {
            beh.add_mob_type(t, v);
        }
    }
    additions::apply(w, d, b);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies a `some_type_dam_up` buff "UndDamUp" to the target with the undead mob types at
/// `[0,3,6,9,12,15][L]`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    und(w, d, lv, some_type_dam_up(arg.skill.clone(), "UndDamUp"));
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    /// Applied to the target with 9 undead entries at the level's value; a level above 5 is clamped to 15.
    pub(crate) fn check_und(id: u32, name: &str) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, id, pc, pc, 4).0, 0);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 0 }]);
        let types = additions::get(&fx.t.w, pc, name).and_then(|b| b.behavior::<SomeTypeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(types, Some(UNDEAD_TYPES.iter().map(|&t| (t, 12)).collect()));
        fx.check_clean(name);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        cast(&mut fx, id, pc, pc, 6);
        let types = additions::get(&fx.t.w, pc, name).and_then(|b| b.behavior::<SomeTypeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(types, Some(UNDEAD_TYPES.iter().map(|&t| (t, 15)).collect()));
    }

    #[test]
    fn und_dam_up_lv4_trace() {
        check_und(509, "UndDamUp");
    }
}
