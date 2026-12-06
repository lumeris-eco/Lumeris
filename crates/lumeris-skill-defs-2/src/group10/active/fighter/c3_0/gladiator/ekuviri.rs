//! Gladiator skill Ekuviri: raises the minimum attack toward the maximum.
//! Registered ids: 2484.

use lumeris_db::buff::BuffFlag;
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const MIN_ATTACK: [f32; 6] = [0.0, 0.63, 0.77, 0.85, 0.94, 1.0];

/// `(variable, (max, min) of the base, the *_skill field)`.
type Row = (&'static str, fn(&Status) -> (u16, u16), var_stat::Field);
const ROWS: [Row; 4] = [
    ("Ekuviri_min_atk1", |s| (s.max_atk1, s.min_atk1), |s| &mut s.min_atk1_skill),
    ("Ekuviri_min_atk2", |s| (s.max_atk2, s.min_atk2), |s| &mut s.min_atk2_skill),
    ("Ekuviri_min_atk3", |s| (s.max_atk3, s.min_atk3), |s| &mut s.min_atk3_skill),
    ("Ekuviri_min_matk", |s| (s.max_matk, s.min_matk), |s| &mut s.min_matk_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts "Ekuviri" on `d` for `60000·lv` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 60000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "Ekuviri", life, life, beh));
}

/// For each attack stat, its skill minimum gains `(max - min) × MIN_ATTACK[level]` (truncated to i32,
/// stored), sets the flag, BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // a level outside the table adds nothing
    let Some(&k) = MIN_ATTACK.get(lv_index(c)) else { return };
    let Ok(x) = w.actor(a) else { return };
    let adds = ROWS.map(|(_, base, _)| {
        let (max, min) = base(&x.status);
        cast_i32_f32((i32::from(max) - i32::from(min)) as f32 * k)
    });
    for ((name, _, f), v) in ROWS.into_iter().zip(adds) {
        c.set_var(name, v);
        add(w, a, f, v);
    }
    flag(w, a, BuffFlag::WaveDamageFixed3RD, true);
    bc(w, a, true);
}

/// Removes the stored additions, clears the flag, BC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    for (name, _, f) in ROWS {
        add(w, a, f, c.var(name).wrapping_neg());
    }
    flag(w, a, BuffFlag::WaveDamageFixed3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::cast;

    /// lv 2: atk1 100..200 → min_atk1_skill += 77; reverted on removal.
    #[test]
    fn ekuviri_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.min_atk1 = 100;
            a.status.max_atk1 = 200;
        }
        assert_eq!(cast(&mut fx, 2484, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Ekuviri".into(), target: pc, life: 120000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.min_atk1_skill), Ok(77));
        additions::remove(&mut fx.t.w, pc, "Ekuviri");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.min_atk1_skill), Ok(0));
        assert!(fx.rng_args().is_empty());
    }
}
