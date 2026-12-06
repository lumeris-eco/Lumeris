//! Blacksmith skill 2224: rock crash, a physical hit that is stronger on rock mobs and may stiffen.
//! Registered ids: 2224.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_mob_type, check_valid_attack_target};
use lumeris_skill::prelude::*;

/// `d` must be a valid attack target (`check_valid_attack_target`), else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// `k = 1.0` (+`1.0*lv` on a mob whose type name contains "rock"); `physical_attack_1(d, k)`, then a Stiff resist
/// roll at rate `10+10*lv` → `stiff(5000)`. RNG: [`physical_attack_1` draws] → the resist roll `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 1.0f32;
    if w.resolve(d).is_some_and(|m| check_mob_type(&m.actor, "rock")) {
        factor += 1.0f32 * f32::from(lv);
    }
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
    let rate = 10 + 10 * i32::from(lv);
    // resist roll
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stiff, rate) {
        let b = stiff(w, arg.skill.clone(), d, 5000);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use lumeris_db::mob::{MobData, MobType};
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 2 on a ROCK mob: k 1.0+2.0, rate 30: draw 29 applies Stiff(5000).
    #[test]
    fn rock_crash_lv2_on_rock_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Some(m) = fx.t.w.actor_mut(mob).ok().and_then(|a| a.as_mob_mut()) {
            m.base_data = Some(Arc::new(MobData { mob_type: MobType::ROCK_MATERIAL, ..Default::default() }));
        }
        fx.script(PHYS.into_iter().chain([29]));
        assert_eq!(cast(&mut fx, 2224, pc, mob, 2).0, 0);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(fx.trace(), [phys(1.0f32 + 2.0f32), apply("Stiff", mob, 5000)]);
        fx.check_clean("2224 lv2");
    }

    /// A non-rock mob keeps k 1.0; draw 20 is not below rate 20: no Stiff.
    #[test]
    fn rock_crash_plain_mob_roll_fails() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS.into_iter().chain([20]));
        cast(&mut fx, 2224, pc, mob, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys(1.0)]);
    }

    /// The caster itself is no valid target: -14.
    #[test]
    fn rock_crash_try_cast_invalid_target() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2224, pc, pc, 1).0, -14);
    }
}
