//! Partner skill 15331: damage drain.
//! Registered ids: 15331.

use lumeris_map_core::combat::damage::{AttackResult, DefType, apply_damage_1, calc_damage_1};
use lumeris_map_core::combat::skill_util::show_vessel;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::welem;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `dmg = calc_damage_1(true, s, d, Def, e, attack_elements[e], 3.5)` with `e` the caster's weapon element; damages
/// `d` and shows a vessel, then applies `-dmg` to `s` and shows a vessel. RNG: [`calc_damage_1` draws].
// intentional: no affected actors are listed; the client shows the numbers through the two vessels
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let e = welem(w, s);
    let ev = w.resolve(s).map_or(0, |x| x.actor.attack_elements[e]);
    let dmg = calc_damage_1(w, true, s, d, Some(arg), DefType::Def, e, ev, 3.5, 0.0);
    apply_damage_1(w, s, d, dmg, None);
    show_vessel(w, d, dmg, 0, 0, AttackResult::Hit);
    apply_damage_1(w, s, s, dmg.wrapping_neg(), None);
    show_vessel(w, s, dmg.wrapping_neg(), 0, 0, AttackResult::Hit);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    /// PC → mob: one `calc_damage_1`; `apply_damage_1` does not move HP (only hate, death and wear), so HP is unchanged
    /// and the two vessels carry the numbers.
    #[test]
    fn yukimori_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| {
            let a = w.actor_mut(pc).unwrap();
            a.hp = 500;
            (a.status.min_atk1, a.status.max_atk1) = (50, 50);
        });
        // `apply_damage_1` draws a weapon wear roll on each of the two calls
        fx.script([6, 10, 40, 17, 50, 6000, 6000]);
        fcast!(fx, 15331, pc, mob, 1);
        fx.rng_args();
        assert_eq!(fx.t.w.actor(mob).unwrap().hp, 1000);
        assert_eq!(fx.t.w.actor(pc).unwrap().hp, 500);
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Phys { .. })));
    }
}
