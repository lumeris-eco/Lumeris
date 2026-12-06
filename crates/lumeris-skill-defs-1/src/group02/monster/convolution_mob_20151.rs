//! Monster skill 20151: convolution, an area physical attack that may slow.
//! Registered ids: 20151.

use lumeris_map_core::combat::additions::{self, concrete::slow_foot};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each valid target t in `area(s, 200, false)` rolls SlowFoot at 50 against t → `slow_foot(750 + 250 * lv)` on
/// **`d`**; then `physical_attack_2(list, caster weapon element, 8.7)`.
/// RNG: one roll per target, then `physical_attack_2` draws.
// intentional: the roll is t's, but the slow lands on `d`, once per successful roll; the client shows the debuff on
// `d`
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(e) = w.actor(s).map(|a| a.weapon_element()) else { return };
    let list = targets(w, s, s, 200, false);
    for &t in &list {
        // one roll per target
        if can_addition_apply_default(w, s, t, DefaultAdditions::SlowFoot, 50) {
            let b = slow_foot(w, arg.skill.clone(), d, 750 + 250 * i32::from(lv));
            additions::apply(w, d, b);
        }
    }
    physical_attack_2(w, s, &list, arg, e, 8.7);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group02::monster::phalanx_7529::tests::mob_area;

    /// Both rolls miss: no SlowFoot; one physical attack k 8.7 over the PC and the partner.
    #[test]
    fn convolution_mob_trace() {
        let (fx, tr) = mob_area(20151, &[50, 50], None);
        assert_eq!(tr, [Tr::Phys { n: 2, element: 0, atk_bonus: 8.7, def_type: 0, overload: 2 }]);
        assert_eq!(&fx.rng_args()[..2], [(0, 99), (0, 99)]);
    }

    /// The roll succeeds on the partner (second in area order), but the SlowFoot (lv 1: 1000 ms) lands on `d` = the
    /// PC; the partner is never slowed.
    #[test]
    fn convolution_mob_edge_slow_foot_on_d_actor() {
        let (fx, tr) = mob_area(20151, &[50, 49], None);
        assert_eq!(tr.first(), Some(&Tr::Apply { name: "SlowFoot".into(), target: fx.pc, life: 1000 }));
        assert!(!additions::has(&fx.t.w, fx.partner, "SlowFoot"));
        fx.rng_args();
    }
}
