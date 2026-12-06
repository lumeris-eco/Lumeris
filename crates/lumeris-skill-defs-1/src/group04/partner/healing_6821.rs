//! Partner skill 6821: healing, a holy heal on the target or the caster.
//! Registered ids: 6821.

use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{dead, live};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// t = d when it is alive, else s; dead t → nothing; `magic_attack_4(t, IgnoreAll, Holy, -1.0)`.
/// RNG: [`magic_attack_4` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let t = if live(w, d) { d } else { s };
    if dead(w, t) {
        return;
    }
    magic_attack_4(w, s, t, arg, DefType::IgnoreAll, Element::Holy, -1.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, relement};

    #[test]
    fn healing_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        fcast!(fx, 6821, partner, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Holy as u8, k: -1.0 }, relement()]);
    }
}
