//! Sorcerer skill 3299: the follow-up of Energy Barn, neutral damage on the mobs around the target.
//! Registered ids: 3299.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every mob within 100 of `d`, itself included (no validity check: allied and summoned mobs too), takes
/// `magic_attack_6(Neutral, 3.0)`. RNG: [magic attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list: Vec<_> =
        area::area(w, d, 100, true).into_iter().filter(|&a| w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Mob)).collect();
    magic_attack_6(w, s, &list, arg, Element::Neutral, 3.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// Around the mob: the mob alone (PC and partner are not mobs).
    #[test]
    fn energy_barn_seq_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3299, 1, pc, Some(mob)), 0);
        fx.script(MAG);
        let a = run(&mut fx, 3299, 1, pc, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Neutral, 3.0)]);
        assert_eq!(a.affected_actors, [mob]);
    }
}
