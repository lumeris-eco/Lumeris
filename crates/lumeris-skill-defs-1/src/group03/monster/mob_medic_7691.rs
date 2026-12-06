//! MobMedic: the caster heals itself for a tenth of its max HP.
//! Registered ids: 7691.

use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Self heal: a fixed Holy hit of `-(max_hp * 0.1)` (f32) on the caster.
/// RNG: the `fix_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(max_hp) = w.resolve(s).map(|a| a.actor.max_hp) else { return };
    fix_attack_1(w, s, s, arg, Element::Holy, -(max_hp as f32 * 0.1f32));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// MaxHP 1000: a -100 fix on the caster only.
    #[test]
    fn mob_medic_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.max_hp = 1000;
        }
        fx.t.w.rng_test.strict = false;
        let arg = cast(&mut fx, 7691, mob, pc, 1);
        assert_eq!(fx.trace()[0], Tr::Fix { dmg: -100 });
        assert_eq!(arg.affected_actors, [mob]);
        fx.check_clean("7691");
    }
}
