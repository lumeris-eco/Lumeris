//! Partner skill 6718: accept, a dark magic area attack around the target.
//! Registered ids: 6718.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid target within 150 of d, `magic_attack_6(Dark, 4.2)`. RNG: [`magic_attack_6` draws].
// intentional: the area excludes the clicked target, so it is not hit
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, d, 150, false);
    magic_attack_6(w, s, &list, arg, Element::Dark, 4.2);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    /// Partner → mob: the clicked mob is excluded, the PC is not a valid target, so the magic hit gets an empty list.
    #[test]
    fn accept_excludes_target() {
        let mut fx = SkillFixture::new();
        fcast!(fx, 6718, partner, mob, 1);
        assert!(fx.rng_args().is_empty());
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&Tr::Area { center: MOB_POS, r: 150, n: 2 }));
        assert!(!tr.iter().any(|t| matches!(t, Tr::Magic { n, .. } if *n > 0)), "{tr:?}");
    }
}
