//! Gugu Poison: poisons everyone near the caster.
//! Registered ids: 20001.

use lumeris_map_core::combat::additions::{self, concrete::poison};
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// `poison` for 10000 ms on every valid target within 500 of the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in targets(w, s, s, 500, false) {
        let b = poison(w, arg.skill.clone(), act, 10000);
        additions::apply(w, act, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr};

    #[test]
    fn gugu_poison_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        run(&mut fx, 20001, mob, pc, 1);
        let t = tr(&mut fx);
        assert!(t.contains(&Tr::Apply { name: "Poison".into(), target: pc, life: 10000 }));
        assert!(t.contains(&Tr::Apply { name: "Poison".into(), target: partner, life: 10000 }));
        assert!(fx.rng_args().is_empty());
    }
}
