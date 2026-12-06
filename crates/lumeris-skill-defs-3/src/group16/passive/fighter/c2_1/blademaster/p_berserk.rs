//! Berserk (Blade Master passive): a low-HP trigger passive.
//! Registered ids: 700.

use lumeris_map_core::combat::additions::concrete::berserk;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::apply_passive;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `low_hp = (max_hp * (0.05 + 0.05 * lv)) as i32`, f32.
fn low_hp(max_hp: u32, lv: u8) -> i32 {
    cast_i32_f32(max_hp as f32 * (0.05f32 + 0.05f32 * f32::from(lv)))
}

/// Applies passive "P_BERSERK" on the caster, active iff `hp <= low_hp` at refresh time. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some((hp, max)) = w.resolve(s).map(|a| (a.actor.hp, a.actor.max_hp)) else { return };
    let active = i64::from(hp) <= i64::from(low_hp(max, lv));
    apply_passive(w, s, arg, "P_BERSERK", active, start, end);
}

/// When `activated`, applies `berserk(skill, 30000)`.
// intentional: applying an addition sets `activated` only after the start handler returns, so it is false here and
// the berserk addition never applies (a working no-op)
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if c.activated {
        additions::apply(w, a, berserk(c.skill.clone(), 30000));
    }
}

/// Empty.
fn end(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::traced;

    /// Expected values, max_hp 1000/3333/10000: lv1 100/333/1000 … lv5 300/999/3000. The fixture PC is at full
    /// HP, so the passive is stored inactive.
    #[test]
    fn p_berserk_trace() {
        let want = [[100, 333, 1000], [150, 499, 1500], [200, 666, 2000], [250, 833, 2500], [300, 999, 3000]];
        for (lv, row) in (1u8..=5).zip(want) {
            for (m, v) in [1000u32, 3333, 10000].into_iter().zip(row) {
                assert_eq!(low_hp(m, lv), v, "lv {lv} max {m}");
            }
        }
        traced(&mut SkillFixture::new(), 700, 1, "P_BERSERK", false);
    }

    /// At low HP the passive starts, but the berserk addition is never applied.
    #[test]
    fn p_berserk_never_applies_berserk() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 50;
        }
        traced(&mut fx, 700, 5, "P_BERSERK", true);
        assert!(!additions::has(&fx.t.w, pc, "Berserk"));
    }
}
