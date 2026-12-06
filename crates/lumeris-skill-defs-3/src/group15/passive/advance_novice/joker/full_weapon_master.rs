//! Joker skill 990: Full Weapon Master, a passive that raises attack, melee hit and critical rate.

use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

/// Applies an always-active `default_passive_skill` named `name` on `target`, with `start`/`end` as its handlers.
pub(crate) fn passive(
    w: &mut World,
    target: ActorKey,
    arg: &SkillArg,
    name: &str,
    start: Option<BehFn>,
    end: Option<BehFn>,
) {
    let mut b = default_passive_skill(arg.skill.clone(), name, true);
    b.beh.push(Box::new(FnBehavior { start, end, ..Default::default() }));
    additions::apply(w, target, b);
}

const FIELDS: [(&str, Field); 8] = [
    ("FullWeaponMaster_max_atk1", |s| &mut s.max_atk1_skill),
    ("FullWeaponMaster_max_atk2", |s| &mut s.max_atk2_skill),
    ("FullWeaponMaster_max_atk3", |s| &mut s.max_atk3_skill),
    ("FullWeaponMaster_min_atk1", |s| &mut s.min_atk1_skill),
    ("FullWeaponMaster_min_atk2", |s| &mut s.min_atk2_skill),
    ("FullWeaponMaster_min_atk3", |s| &mut s.min_atk3_skill),
    ("FullWeaponMaster_hit_melee", |s| &mut s.hit_melee_skill),
    ("FullWeaponMaster_cri", |s| &mut s.cri_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PC only: applies the always-active passive `"FullWeaponMaster"`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_ok() {
        passive(w, s, arg, "FullWeaponMaster", Some(start), Some(end));
    }
}

/// Adds `70 + 12 * lv` to min/max atk1-3, `24 + 12 * lv` to hit_melee and `4 + 2 * lv` to cri, then broadcasts
/// `ChangeStatus`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = i32::try_from(lv_index(c)).unwrap_or(0);
    let v = |i: usize| match i {
        0..6 => 70 + 12 * l,
        6 => 24 + 12 * l,
        _ => 4 + 2 * l,
    };
    let list: Vec<_> = FIELDS.iter().enumerate().map(|(i, &(k, f))| (k, f, v(i))).collect();
    var_stat::start(w, a, c, &list);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

/// Takes the bonuses back and broadcasts `ChangeStatus`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    fn st(fx: &SkillFixture) -> Option<(i16, i16, i16, i16)> {
        fx.t.w
            .actor(fx.pc)
            .ok()
            .map(|a| (a.status.max_atk3_skill, a.status.min_atk1_skill, a.status.hit_melee_skill, a.status.cri_skill))
    }

    /// lv 3: atk +106, hit +60, cri +10; removal reverts; a mob caster gets nothing.
    #[test]
    fn full_weapon_master_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 990, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "FullWeaponMaster".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx), Some((106, 106, 60, 10)));
        additions::remove(fx.w(), pc, "FullWeaponMaster");
        assert_eq!(st(&fx), Some((0, 0, 0, 0)));
        fx.trace();
        run(&mut fx, 990, 3, mob, mob);
        assert!(fx.trace().is_empty());
        fx.check_clean("990");
    }
}
