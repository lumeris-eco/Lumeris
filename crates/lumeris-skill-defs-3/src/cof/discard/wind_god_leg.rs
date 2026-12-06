//! Wind God Leg: a fixed neutral kick that stuns and hits harder when the target is parrying.
//! Registered ids: 20007.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_skill::prelude::*;

use crate::sunflower::assumptio::effect_on;

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// A target with `Parry` gets `stun` for 5000 ms, show-effect 5133 (from the target) and a neutral fixed attack of
/// 888; any other target takes a neutral fixed attack of 100. RNG: the fixed attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if additions::has(w, d, "Parry") {
        let b = stun(w, arg.skill.clone(), d, 5000);
        additions::apply(w, d, b);
        effect_on(w, d, d, 5133, 0xFF, 0xFF);
        fix_attack_1(w, s, d, arg, Element::Neutral, 888.0);
    } else {
        fix_attack_1(w, s, d, arg, Element::Neutral, 100.0);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::default_buff;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::cof::discard::cloud_palm::tests::HIT_PC;
    use crate::sunflower::passive_str::tests::{run, tr};

    #[test]
    fn wind_god_leg_trace() {
        let mut fx = SkillFixture::new();
        fx.script([HIT_PC[0]]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 20007, mob, pc, 1);
        assert_eq!(tr(&mut fx), [Tr::Fix { dmg: 100 }, Tr::Magic { n: 1, element: Element::Neutral as u8, k: 100.0 }]);
        assert_eq!(fx.rng_args(), [(0, 3500)]);
    }

    /// Parrying PC: stun for 5000 ms, then a fixed attack of 888.
    #[test]
    fn wind_god_leg_parry() {
        let mut fx = SkillFixture::new();
        fx.script(HIT_PC);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| additions::apply(w, pc, default_buff(None, "Parry", 60_000)));
        fx.trace();
        run(&mut fx, 20007, mob, pc, 1);
        assert_eq!(
            tr(&mut fx),
            [
                Tr::Apply { name: "Stun".into(), target: pc, life: 5000 },
                Tr::Fix { dmg: 888 },
                Tr::Magic { n: 1, element: Element::Neutral as u8, k: 888.0 },
            ]
        );
        assert_eq!(fx.rng_args(), [(0, 3500), (0, 99)]);
        fx.check_clean("20007");
    }
}
