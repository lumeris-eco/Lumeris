//! Plant damage up (Alchemist passive): the "DemonBody" passive that adds a share of the attack totals.
//! Registered ids: 406.

use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::var_stat::Field;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group15::passive::advance_novice::joker::full_weapon_master::passive;

/// `(variable key, base stat, skill field)` in apply order; the min_atk rows take the max_atk value (see `start`).
type Base = fn(&Status) -> u16;
const ROWS: [(&str, Base, Field); 8] = [
    ("DemonBody_addmaxatk1", |s| s.max_atk1, |s| &mut s.max_atk1_skill),
    ("DemonBody_addmaxatk2", |s| s.max_atk2, |s| &mut s.max_atk2_skill),
    ("DemonBody_addmaxatk3", |s| s.max_atk3, |s| &mut s.max_atk3_skill),
    ("DemonBody_addminatk1", |s| s.max_atk1, |s| &mut s.min_atk1_skill),
    ("DemonBody_addminatk2", |s| s.max_atk2, |s| &mut s.min_atk2_skill),
    ("DemonBody_addminatk3", |s| s.max_atk3, |s| &mut s.min_atk3_skill),
    ("DemonBody_addmaxmatk", |s| s.max_matk, |s| &mut s.max_matk_skill),
    ("DemonBody_addminmatk", |s| s.min_matk, |s| &mut s.min_matk_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive `"DemonBody"` on `d`. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, d, arg, "DemonBody", Some(start), Some(end));
}

/// `rate = lv * 0.05` (f32); adds `(stat * rate) as i32` of the current totals to max/min atk1-3 and max/min matk.
// each row stores the amount it actually added (the min_atk rows add the max_atk share), so `end` takes back exactly
// what `start` added and re-procs never leave a remainder
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let rate = f32::from(u8::try_from(lv_index(c)).unwrap_or(0)) * 0.05;
    let Some(st) = w.resolve(a).map(|x| x.actor.status.clone()) else { return };
    for (key, base, f) in ROWS {
        let v = cast_i32_f32(f32::from(base(&st)) * rate);
        c.set_var(key, v);
        add(w, a, f, v);
    }
}

/// Takes every stored amount back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    for (key, _, f) in ROWS {
        add(w, a, f, c.var(key).wrapping_neg());
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::{self, BaseKind};
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    #[test]
    fn pla_dam_up_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 406, 1, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DemonBody".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("406");
    }

    /// No min_atk drift: start on max_atk1 200 / min_atk1 100 at lv 2 (rate 0.1) adds 20 to both and the
    /// end takes the same 20 back, so repeated re-procs leave min_atk1_skill at 0.
    #[test]
    fn pla_dam_up_min_atk_does_not_drift() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        for _ in 0..3 {
            if let Ok(a) = fx.t.w.actor_mut(pc) {
                (a.status.max_atk1, a.status.min_atk1) = (200, 100);
            }
            let mut c = AdditionCore::new(
                "DemonBody",
                BaseKind::Passive,
                Some(lumeris_db::skill::Skill { level: 2, ..Default::default() }),
                0,
                0,
            );
            start(fx.w(), pc, &mut c);
            let st = fx.t.w.actor(pc).map(|a| (a.status.max_atk1_skill, a.status.min_atk1_skill)).ok();
            assert_eq!(st, Some((20, 20)));
            assert_eq!(c.var("DemonBody_addminatk1"), 20);
            end(fx.w(), pc, &mut c);
            let st = fx.t.w.actor(pc).map(|a| (a.status.max_atk1_skill, a.status.min_atk1_skill)).ok();
            assert_eq!(st, Some((0, 0)));
        }
        assert!(!additions::has(&fx.t.w, pc, "DemonBody"));
    }
}
