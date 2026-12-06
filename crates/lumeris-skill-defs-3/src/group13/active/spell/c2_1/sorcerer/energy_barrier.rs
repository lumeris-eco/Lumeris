//! Energy Barrier (Sorcerer): raises defence of the allies around the caster.
//! Registered ids: 3275.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::{area, default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 2] = [("Def", |s| &mut s.def_skill), ("DefAdd", |s| &mut s.def_add_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Life by level; every actor within 250 of the caster (itself included) that is no valid attack target loses
/// "DivineBarrier", gets the "EnergyBarrier" buff for `life` ms and show-effect 5168. RNG: none.
// intentional: the duration decreases with the level, as the client shows it
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = match lv {
        1 => 600000,
        2 => 500000,
        3 => 400000,
        4 => 300000,
        5 => 200000,
        _ => 0,
    };
    for act in area::area(w, s, 250, true) {
        if !check_valid_attack_target(w, s, act) {
            additions::remove(w, act, "DivineBarrier");
            let b = default_buff(arg.skill.clone(), "EnergyBarrier", life, life, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
            additions::apply(w, act, b);
            send_effect(w, act, 5168);
        }
    }
}

/// def +{3,3,6,6,9}, def_add +{5,10,10,15,15} by the skill level, sets `DefUp` and `DefRateUp`, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (def, add) = match c.skill.as_ref().map_or(0, |s| s.level) {
        1 => (3, 5),
        2 => (3, 10),
        3 => (6, 10),
        4 => (6, 15),
        5 => (9, 15),
        _ => (0, 0),
    };
    let [(k1, f1), (k2, f2)] = FIELDS;
    var_stat::start(w, a, c, &[(k1, f1, def), (k2, f2, add)]);
    set_flag(w, a, BuffFlag::DefUp, true);
    set_flag(w, a, BuffFlag::DefRateUp, true);
    bc(w, a);
}

/// Reverts the stat changes, clears both flags, BUFF_CHANGE.
// intentional: the flags are cleared even if another buff set them
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    set_flag(w, a, BuffFlag::DefUp, false);
    set_flag(w, a, BuffFlag::DefRateUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    fn def(fx: &SkillFixture, k: ActorKey) -> (i16, i16) {
        fx.t.w.actor(k).map(|a| (a.status.def_skill, a.status.def_add_skill)).unwrap_or_default()
    }

    /// lv 5: the caster (self included) and the partner get 200000 ms, def +9/+15; the mob is a valid target.
    #[tokio::test(start_paused = true)]
    async fn energy_barrier_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, partner) = (fx.pc, fx.partner);
        assert_eq!(cast(&mut fx, 3275, pc, pc, 5).0, 0);
        let tr = fx.trace();
        assert!(tr.contains(&apply("EnergyBarrier", pc, 200000)));
        assert!(tr.contains(&apply("EnergyBarrier", partner, 200000)));
        assert!(!tr.iter().any(|t| matches!(t, Tr::Apply { target, .. } if *target == fx.mob)));
        assert!(fx.rng_args().is_empty());
        assert_eq!(def(&fx, partner), (9, 15));
        assert!(flag(&fx, partner, BuffFlag::DefRateUp));
        fx.t.advance(200_001).await;
        assert_eq!(def(&fx, partner), (0, 0));
        assert!(!flag(&fx, partner, BuffFlag::DefUp));
        fx.check_clean("3275");
    }

    /// The duration decreases with the level (lv 1 lasts 600 s).
    #[test]
    fn energy_barrier_duration_decreases_with_level() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        cast(&mut fx, 3275, pc, pc, 1);
        assert!(fx.trace().contains(&apply("EnergyBarrier", pc, 600000)));
    }
}
