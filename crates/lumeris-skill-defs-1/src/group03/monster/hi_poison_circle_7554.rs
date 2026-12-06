//! Monster skill 7554: a poison circle around the caster.
//! Registered ids: 7554.

use lumeris_map_core::combat::additions::{self, concrete::{poison, stun}};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears `d_actor`; every valid attack target within 300 of the caster gets `poison(5000)`, then a `stun(5000)`
/// is built but never applied, then the poison is applied a second time.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    for i in area::targets(w, s, s, 300, false) {
        let p = poison(w, arg.skill.clone(), i, 5000);
        let enabled = p.core.enabled;
        additions::apply(w, i, p);
        // intentional: the stun is built and dropped, but building it still grants "BOSSStunImmune" on a boss
        let _ = stun(w, arg.skill.clone(), i, 5000);
        // intentional: the client sees the same poison end and start again (no stun). A fresh poison stands in
        // for the re-applied one and copies the first one's `enabled`, because the re-applied poison is the first
        // one, whose boss check has already run
        let mut again = poison(w, arg.skill.clone(), i, 5000);
        again.core.enabled = enabled;
        additions::apply(w, i, again);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Mob caster: PC and partner each get Poison applied twice (5000 ms), no Stun.
    #[test]
    fn hi_poison_circle_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        fx.script([]);
        cast(&mut fx, 7554, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        let poison = |t| Tr::Apply { name: "Poison".into(), target: t, life: 5000 };
        assert_eq!(fx.trace(), [Tr::Area { center: MOB_POS, r: 300, n: 2 }, poison(pc), poison(pc), poison(partner), poison(partner)]);
        assert_eq!(adds(&fx, pc), ["Poison"]);
        fx.check_clean("7554");
    }

    /// Poison is applied twice and the stun never.
    #[test]
    fn hi_poison_circle_applies_poison_twice_never_stun() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        cast(&mut fx, 7554, mob, pc, 1);
        let applied: Vec<_> = fx.trace().into_iter().filter(|t| matches!(t, Tr::Apply { target, .. } if *target == pc)).collect();
        assert_eq!(applied.len(), 2);
        assert!(!adds(&fx, pc).contains(&"Stun".to_owned()));
    }

    /// Building the unused stun grants "BOSSStunImmune" on a boss target.
    #[test]
    fn hi_poison_circle_boss_gets_stun_immune() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        boss(&mut fx, mob);
        fx.script([]);
        // the PC casts on the boss mob (a valid attack target)
        cast(&mut fx, 7554, pc, mob, 1);
        assert_eq!(adds(&fx, mob), ["BOSSPoisonImmune", "Poison", "BOSSStunImmune"]);
    }
}
