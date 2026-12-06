//! MobIsSeN: a frontal cone strike that can knock possessions off the PCs it hits.
//! Registered ids: 7764.

use lumeris_db::global::PossessionPosition;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::possession_cancel;
use lumeris_skill::prelude::*;

pub(crate) use lumeris_skill::kit::area::{Cone, cone_targets};

/// The facing cone per direction 0..=7, two cells deep.
const CONE: Cone = [
    &[(1, -1), (0, -1), (-1, -1), (2, -2), (1, -2), (0, -2), (-1, -2), (-2, -2)],
    &[(-1, 0), (0, -1), (-2, -2), (-2, -1), (-2, 0)],
    &[(-1, 1), (-1, 0), (-1, -1), (-2, 2), (-2, 1), (-2, 0), (-2, -1), (-2, -2)],
    &[(-1, 0), (0, 1), (-2, 2), (-2, 1), (-2, 0)],
    &[(1, 1), (0, 1), (-1, 1), (2, 2), (1, 2), (0, 2), (-1, 2), (-2, 2)],
    &[(1, 0), (0, 1), (2, 2), (2, 1), (2, 0)],
    &[(1, 1), (1, 0), (1, -1), (2, 2), (2, 1), (2, 0), (2, -1), (2, -2)],
    &[(1, 0), (0, -1), (2, -2), (2, -1), (2, 0)],
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The facing cone (range 250, two cells deep); for each PC hit, `rnd(0, 99) < 30 + 10 * lv` →
/// `possession_cancel(pc, None)`; then `physical_attack_2` over the list with the caster's weapon element, k 3.0.
/// RNG: one `rnd(0, 99)` per PC hit, in list order, then the `physical_attack` draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 30 + 10 * i32::from(lv);
    // intentional: direction 8 (no facing) has no cone entry, so the skill ends here
    let Some(list) = cone_targets(w, s, 250, 2, &CONE) else { return };
    for &act in &list {
        // one draw per PC hit
        if w.pc(act).is_ok() && w.rnd(0, 99) < rate {
            possession_cancel(w, act, PossessionPosition::None);
        }
    }
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &list, arg, element, 3.0f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Mob facing West (dir 90): PC at (-1, 0) and partner at (-1, 1) are in the cone; lv 1 rate 40: the PC roll
    /// 40 keeps the possession, then one physical attack over both.
    #[test]
    fn mob_is_sen_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.dir = 90;
        }
        fx.script([40].into_iter().chain(PHYS).chain(PHYS));
        cast(&mut fx, 7764, mob, pc, 1);
        assert_eq!(fx.rng_args()[0], (0, 99));
        assert_eq!(fx.trace()[1], Tr::Phys { n: 2, element: Element::Neutral as u8, atk_bonus: 3.0, def_type: 0, overload: 2 });
        fx.check_clean("7764");
    }

    /// Facing South: neither (-1, 0) nor (-1, 1) is in the cone; an empty physical attack, no draw.
    #[test]
    fn mob_is_sen_out_of_cone() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        cast(&mut fx, 7764, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert!(matches!(fx.trace()[1], Tr::Phys { n: 0, .. }));
    }

    /// Facing 360 ("no direction"): the skill ends before the area.
    #[test]
    fn mob_is_sen_no_direction_aborts() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.dir = 360;
        }
        fx.script([]);
        cast(&mut fx, 7764, mob, pc, 1);
        assert!(fx.trace().is_empty());
    }
}
