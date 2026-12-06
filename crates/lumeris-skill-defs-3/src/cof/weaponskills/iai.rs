//! Iai (weapon skill): spends 3 EP on a heavy single blow.
//! Registered ids: 20004.

use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::damage::{DefType, physical_attack_5};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::{EventType, dispatch};
use lumeris_skill::prelude::*;

/// 0 for a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// With at least 3 EP: EP -= 3, an HP/MP/SP update event to the caster, then a neutral physical attack on `d`
/// (`DefType::Def`, x1.5, 5% life steal); otherwise ends and removes "IaiStanceActive" (no skill creates it).
/// RNG: the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(ep) = w.resolve(s).map(|a| a.actor.ep) else { return };
    if ep >= 3 {
        if let Ok(a) = w.actor_mut(s) {
            a.ep = ep - 3;
        }
        dispatch(w, EventType::HpmpspUpdate, s, s, None);
        physical_attack_5(w, s, &[d], arg, DefType::Def, Element::Neutral, 0, 1.5, false, 0.05, false);
    } else {
        additions::end_and_remove(w, s, "IaiStanceActive");
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr, try_};

    /// One PC→mob physical attack hit on the fixture: hit/avoid/crit/guard, atk, weapon wear.
    pub(crate) const PHYS: [i32; 6] = [6, 10, 40, 17, 0, 6000];

    #[test]
    fn iai_try_cast_needs_valid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 20004, pc, Some(mob)), 0);
        assert_eq!(try_(&mut fx, 20004, pc, Some(pc)), -14);
    }

    /// EP 5: EP 2, HP/MP/SP update to the caster, neutral physical attack (`DefType::Def`, x1.5) on `d`.
    #[test]
    fn iai_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.ep = 5;
        }
        let sid = fx.sid;
        fx.t.ops(sid);
        run(&mut fx, 20004, pc, mob, 1);
        let phys = Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 1.5, def_type: DefType::Def as u8, overload: 5 };
        assert_eq!(tr(&mut fx), [phys]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.ep), Ok(2));
        assert_eq!(fx.rng_args().len(), 6);
        fx.check_clean("20004");
    }

    /// EP 2: no attack, no draw.
    #[test]
    fn iai_without_ep() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.ep = 2;
        }
        run(&mut fx, 20004, pc, mob, 1);
        assert!(tr(&mut fx).is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.ep), Ok(2));
    }
}
