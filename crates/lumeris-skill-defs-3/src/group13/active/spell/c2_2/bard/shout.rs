//! Shout: an area stun around the caster.
//! Registered ids: 2366.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable; Shout needs no string instrument.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Each valid attack target of `area(s, 250, true)`: a stun chance of 25 + 5 * lv against the cast target `d`;
/// on success the area target is stunned for 3400 + 600 * lv ms. Random draws: one `(0, 99)` roll per target, none
/// when `d` resists fully or is a boss.
// intentional: the roll reads the cast target, not the area target
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 25 + 5 * i32::from(lv);
    let life = 3400 + 600 * i32::from(lv);
    for act in area::area(w, s, 250, true) {
        if !check_valid_attack_target(w, s, act) {
            continue;
        }
        // when the cast target is gone, the area target rolls instead
        let roll = if w.resolve(d).is_some() { d } else { act };
        if can_addition_apply_default(w, s, roll, DefaultAdditions::Stun, rate) {
            let b = stun(w, arg.skill.clone(), act, life);
            additions::apply(w, act, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 1 self-cast: the mob (only valid target) draws once (rate 30): 29 → Stun 4000.
    #[test]
    fn shout_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([29]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2366, pc, pc, 1).0, 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert!(fx.trace().contains(&apply("Stun", mob, 4000)));
        fx.check_clean("2366");
    }

    /// A boss cast target means no roll and nobody stunned.
    #[test]
    fn shout_boss_cast_target_rolls_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        mob_type(&mut fx, mob, lumeris_db::mob::MobType::ANIMAL_BOSS);
        proc_only(&mut fx, 2366, pc, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert!(!additions::has(&fx.t.w, mob, "Stun"));
    }

    /// A gone cast target makes the area target roll.
    #[test]
    fn shout_gone_target_uses_act() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        lumeris_skill::kit::ground::remove(&mut fx.t.w, partner);
        proc_only(&mut fx, 2366, pc, partner, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert!(additions::has(&fx.t.w, mob, "Stun"));
    }
}
