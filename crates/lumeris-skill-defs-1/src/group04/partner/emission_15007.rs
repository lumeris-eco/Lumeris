//! Partner skill 15007: emission, a strong magic hit that ignores defence on non-boss targets.
//! Registered ids: 15007.

use lumeris_map_core::combat::damage::{DefType, magic_attack_1, magic_attack_4};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{is_boss, welem};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Magic hit on d with the weapon element and factor 20.0, `DefType::IgnoreAll` unless d is a boss.
/// RNG: [`magic_attack_4` / `magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let e = welem(w, s);
    if !is_boss(w, d) {
        magic_attack_4(w, s, d, arg, DefType::IgnoreAll, e, 20.0);
    } else {
        magic_attack_1(w, s, d, arg, e, 20.0);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, relement};

    #[test]
    fn emission_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        fcast!(fx, 15007, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Neutral as u8, k: 20.0 }, relement()]);
        fx.check_clean("15007");
    }
}
