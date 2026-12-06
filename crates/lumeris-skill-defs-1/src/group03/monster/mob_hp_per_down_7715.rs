//! MobHpPerDown: fixed damage of a tenth of the target's current HP.
//! Registered ids: 7715.

use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A fixed Neutral hit of `hp * 0.1` (the target's current HP, f32) from the caster on `d`.
/// RNG: the `fix_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(hp) = w.resolve(d).map(|a| a.actor.hp) else { return };
    fix_attack_1(w, s, d, arg, Element::Neutral, hp as f32 * 0.1f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Target HP 500: a fixed 50.
    #[test]
    fn mob_hp_per_down_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 500;
        }
        fx.t.w.rng_test.strict = false;
        let arg = cast(&mut fx, 7715, mob, pc, 1);
        assert_eq!(fx.trace()[0], Tr::Fix { dmg: 50 });
        assert_eq!(arg.affected_actors, [pc]);
        fx.check_clean("7715");
    }
}
