//! Monster skill 8077: booooom, a self-destructing neutral magic blast around the caster.
//! Registered ids: 8077.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid target within 200 of the caster, the caster appended last, then `magic_attack_6(Neutral, 15.0)`.
/// RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut list = area::targets(w, s, s, 200, false);
    list.push(s);
    magic_attack_6(w, s, &list, arg, Element::Neutral, 15.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, relement};

    /// Mob → PC: PC and partner around the mob (both valid for the mob) plus the mob itself, one magic hit of k 15.0.
    #[test]
    fn booooom_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 0, 0]);
        fcast!(fx, 8077, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0); 3]);
        assert_eq!(
            fx.trace(),
            [Tr::Area { center: MOB_POS, r: 200, n: 2 }, Tr::Magic { n: 3, element: Element::Neutral as u8, k: 15.0 }, relement()]
        );
    }
}
