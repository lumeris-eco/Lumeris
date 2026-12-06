//! Partner skill 6920: holy self-heal.
//! Registered ids: 6920.

use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Heals the caster with `magic_attack_4(IgnoreAll, Holy, -5.3)`. RNG: [`magic_attack_4` draws].
// intentional: the caster always heals itself; the skill's lowest-HP ally search only accepts mobs among allies and so
// never picks anyone, which makes an area scan pointless
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    magic_attack_4(w, s, s, arg, DefType::IgnoreAll, Element::Holy, -5.3);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, relement};

    /// The wounded PC in range is ignored: the partner heals itself.
    #[test]
    fn take_care_of_you_heals_self() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.step(|w| w.actor_mut(pc).unwrap().hp = 1);
        fx.script([0]);
        fcast!(fx, 6920, partner, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Holy as u8, k: -5.3 }, relement()]);
        assert_eq!(fx.t.w.actor(pc).unwrap().hp, 1);
    }
}
