//! Marionest skills 3335, 3337, 3339, 3341: the follow-up blast of a summoned puppet.
//! Registered ids: 3335, 3337, 3339, 3341.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_skill::kit::area::targets;
use lumeris_skill::kit::summon::delete_slave;
use lumeris_skill::prelude::*;

const BONUS: [f32; 6] = [0.0, 1.0, 1.6, 2.4, 3.1, 3.8];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _element: Element) -> i32 {
    0
}

/// `factor = 0.7 + 3 * lv` (+ `[0, 1, 1.6, 2.4, 3.1, 3.8][lv(993)]`); one `magic_attack_6` with `element` over the
/// valid targets within 200 of `d` (`d` included); then the caster's first slave is deleted.
/// RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, element: Element) {
    let mut factor = 0.7f32 + 3f32 * f32::from(lv);
    if let Ok(pc) = w.pc(s) {
        // intentional: skill 993 above level 5 is past the bonus table and ends the skill here
        let Some(&b) = BONUS.get(usize::from(lvmax(pc, 993, &[SkillList::Skills3]))) else { return };
        factor += b;
    }
    let list = targets(w, s, d, 200, true);
    magic_attack_6(w, s, &list, arg, element, factor);
    // an empty slave list deletes nothing; otherwise the oldest slave (`NULL_SLAVE` included) is removed first
    if let Some(first) = w.resolve(s).and_then(|a| a.actor.slaves.first().copied()) {
        delete_slave(w, s, first);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::summon::NULL_SLAVE;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{MAG, entry, mob_at};

    /// 3335 lv 1 around the mob: Fire 3.7; the oldest slave goes first.
    #[test]
    fn sum_mario_cont_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let puppet = mob_at(fx.w(), 30000, 30000);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.slaves = vec![puppet, NULL_SLAVE];
        }
        fx.script(MAG);
        let (e, mut arg) = (entry(3335), fx.arg(3335, 1, pc, mob));
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        let magic: Vec<_> = fx.trace().into_iter().filter(|t| matches!(t, Tr::Magic { .. })).collect();
        assert_eq!(magic, [Tr::Magic { n: 1, element: Element::Fire as u8, k: 0.7f32 + 3f32 }]);
        assert!(fx.t.w.resolve(puppet).is_none());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.slaves.clone()), Ok(vec![NULL_SLAVE]));
        fx.check_clean("3335");
    }

    /// An empty slave list: the damage still lands and the slave step does nothing.
    #[test]
    fn sum_mario_cont_empty_slaves() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(3341));
        let mut arg = fx.arg(3341, 1, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.slaves.is_empty()));
    }
}
