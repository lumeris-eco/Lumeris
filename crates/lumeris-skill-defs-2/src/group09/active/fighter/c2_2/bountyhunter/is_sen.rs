//! Bounty Hunter skill 2400: a cone slash in front of the caster that can knock PC possessions off.
//! Registered ids: 2400.

use lumeris_db::global::{ActorType, PossessionPosition};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax, possession_cancel};
use lumeris_skill::prelude::*;

use super::slash::weapon_element;

pub(crate) use lumeris_skill::kit::area::{Cone, cone_targets};

/// Cone cell offsets per caster direction (0..=7), reach 2.
const RANGE: Cone = [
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

/// `k = 1.75+0.25*lv`, plus `7+level` and next combos 2115/2201/2202 when the PC knows 1117 (`skills3` or dual job).
/// Targets the reach-2 cone inside a 250 area; each PC victim rolls `rnd(0, 99) < 30+10*lv` to cancel its possession
/// (`PossessionPosition::None`); then one physical attack over all victims with the weapon element at `k`.
/// RNG: one roll per PC victim in area order → [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 1.75f32 + 0.25f32 * f32::from(lv);
    let bonus = w.pc(s).map_or(0, |p| lvmax(p, 1117, &[SkillList::Skills3]));
    if bonus > 0 {
        factor += 7.0f32 + f32::from(bonus);
        for id in [2115, 2201, 2202] {
            set_next_combo_skill(w, s, id);
        }
    }
    let rate = 30 + 10 * i32::from(lv);
    // A direction of 360 or more (direction 8) has no table entry and hits nothing.
    let list = cone_targets(w, s, 250, 2, &RANGE).unwrap_or_default();
    for &act in &list {
        if w.resolve(act).is_some_and(|a| a.actor.actor_type() == ActorType::Pc) {
            // one roll per PC victim
            if w.rnd(0, 99) < rate {
                possession_cancel(w, act, PossessionPosition::None);
            }
        }
    }
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// The mob is one cell east: caster facing East (dir 270) hits it with k 2.0.
    #[test]
    fn is_sen_east_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 270;
        }
        assert_eq!(fx.cast(entry(2400), pc, mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace().last(), Some(&phys_tr(1, 2.0, 2)));
    }

    /// Facing West: the mob is behind, the attack hits nobody, no draw.
    #[test]
    fn is_sen_west_misses() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 90;
        }
        assert_eq!(fx.cast(entry(2400), pc, mob, 1), 0);
        assert!(fx.rng_args().is_empty());
    }

    /// dir ≥ 360 (direction 8): no table, nothing hit, no panic.
    #[test]
    fn is_sen_bad_direction_hits_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 360;
        }
        assert_eq!(fx.cast(entry(2400), pc, mob, 1), 0);
        assert!(fx.rng_args().is_empty());
    }
}
