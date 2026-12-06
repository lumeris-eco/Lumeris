//! Event skill 5509: area freeze with water damage.
//! Registered ids: 5509.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, concrete::freeze};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Shows effect 5089 on `d` and returns 0; without a target the effect is skipped.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if let Some(d) = d {
        send_effect(w, d, 5089);
    }
    0
}

/// Every actor within 200 of the caster gets `freeze(5000)` (no resist roll); the damage list keeps them all when
/// `check_valid_attack_target(s, d)` holds, then `magic_attack_6(s, list, Water, 2.0)`. RNG: [`magic_attack_6` draws].
// intentional: the freeze hits allies too, and validity is tested on `d`, not on the actor in the loop, so the damage
// list is every actor or none.
// Actors without a status (items, events, furniture, placed skills) are skipped.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut list = Vec::new();
    for act in area::area(w, s, 200, false) {
        let no_status = w.resolve(act).is_none_or(|a| {
            matches!(a.actor.actor_type(), ActorType::Item | ActorType::Event | ActorType::Furniture | ActorType::FurnitureUnit | ActorType::Skill)
        });
        if no_status {
            continue;
        }
        let b = freeze(w, arg.skill.clone(), act, 5000);
        additions::apply(w, act, b);
        if check_valid_attack_target(w, s, d) {
            list.push(act);
        }
    }
    magic_attack_6(w, s, &list, arg, Element::Water, 2f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 5509).expect("5509 registered")
    }

    /// Mob and partner both freeze; `d` = mob is valid, so both are hit.
    #[test]
    fn colder_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 6000, 0, 6000]);
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        assert_eq!(fx.cast(entry(), pc, mob, 1), 0);
        fx.rng_args();
        let tr = fx.trace();
        let applied: Vec<_> = tr.iter().filter_map(|t| if let Tr::Apply { target, life, .. } = t { Some((*target, *life)) } else { None }).collect();
        assert_eq!(applied, [(mob, 5000), (partner, 5000)]);
        assert!(tr.contains(&Tr::Magic { n: 2, element: Element::Water as u8, k: 2.0 }));
    }

    /// Validity is tested on `d`; with `d` = the caster the damage list is empty, but the freeze still lands on
    /// everyone.
    #[test]
    fn colder_validity_tests_d_actor() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let mut arg = fx.arg(5509, 1, pc, pc);
        fx.t.step(|w| (entry().proc)(w, pc, pc, &mut arg, 1));
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr.iter().filter(|t| matches!(t, Tr::Apply { .. })).count(), 2);
        assert!(tr.contains(&Tr::Magic { n: 0, element: Element::Water as u8, k: 2.0 }));
    }

    #[test]
    fn colder_null_target_try_cast_skips_effect() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!((entry().try_cast)(fx.w(), pc, None, &mut SkillArg::default()), 0);
    }
}
