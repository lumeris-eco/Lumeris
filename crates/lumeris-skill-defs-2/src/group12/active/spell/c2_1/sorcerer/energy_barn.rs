//! Sorcerer skill 3298: Energy Barn, a neutral magic hit that chains into skill 3299.
//! Registered ids: 3298.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

/// 0 on a mob, else -14.
// no target gives -14
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.and_then(|d| w.resolve(d)).is_some_and(|a| a.actor.actor_type() == ActorType::Mob) { 0 } else { -14 }
}

/// `magic_attack_1(d, Neutral, 2.6 + 0.9 * lv)`, then an auto-cast of the follow-up 3299 at the same level after
/// 2000 ms. RNG: [magic attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Neutral, 2.6f32 + 0.9f32 * f32::from(lv));
    arg.auto_cast.push(create_auto_cast_info(3299, lv, 2000, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn energy_barn_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3298, 1, pc, Some(mob)), 0);
        assert_eq!(tc(&mut fx, 3298, 1, pc, Some(pc)), -14);
        assert_eq!(tc(&mut fx, 3298, 1, pc, None), -14);
        fx.script(MAG);
        let a = run(&mut fx, 3298, 2, pc, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Neutral, 2.6f32 + 0.9f32 * 2.0)]);
        assert_eq!(a.auto_cast.len(), 1);
        assert_eq!((a.auto_cast[0].skill_id, a.auto_cast[0].level, a.auto_cast[0].delay), (3299, 2, 2000));
    }
}
