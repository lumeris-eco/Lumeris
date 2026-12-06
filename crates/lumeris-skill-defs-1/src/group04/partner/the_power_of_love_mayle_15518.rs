//! Partner skill 15518: a 12-absorb "MobKyrie" shield on a random ally.
//! Registered ids: 15518.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::i_support_6921::random_ally;
use super::partner_support_skills::common::is_partner;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A partner picks a random ally with [`random_ally`] and gives it a 12000 ms "MobKyrie" buff with 12 absorbs.
/// RNG: per candidate one `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // a stale target key ends the skill
    if w.resolve(d).is_none() {
        return;
    }
    // only partners cast this; a non-partner caster does nothing
    if !is_partner(w, s) {
        return;
    }
    let d = random_ally(w, s, d);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "MobKyrie", 12000, 12000, beh));
}

/// Sets 12 absorbs.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("MobKyrie", 12);
}

/// Clears the absorbs.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("MobKyrie", 0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    #[test]
    fn the_power_of_love_mayle_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        fcast!(fx, 15518, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobKyrie".into(), target: fx.pc, life: 12000 }]);
        assert_eq!(additions::variable(&fx.t.w, fx.pc, "MobKyrie", "MobKyrie"), Some(12));
    }

    /// intentional: with no successful draw the buff stays on the enemy target `d`.
    #[test]
    fn the_power_of_love_mayle_enemy_keeps() {
        let mut fx = SkillFixture::new();
        fx.script([99]);
        fcast!(fx, 15518, partner, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobKyrie".into(), target: fx.mob, life: 12000 }]);
    }

    /// A non-partner caster does nothing and draws nothing.
    #[test]
    fn the_power_of_love_mayle_non_partner() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 15518, pc, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
    }
}
