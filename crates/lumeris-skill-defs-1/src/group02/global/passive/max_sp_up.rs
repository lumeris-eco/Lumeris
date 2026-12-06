//! MaxSPUp: a passive max SP bonus.
//! Registered ids: 102.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

const F: [f32; 6] = [0.0, 0.01, 0.03, 0.06, 0.10, 0.15];
const MIN: [u16; 6] = [0, 10, 20, 30, 40, 60];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive "MaxSPUp". RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "MaxSPUp", true, start, end);
}

/// `v = max(trunc(max_sp * F[lv]), MIN[lv])`, `sp_skill += v as i16`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(level(c));
    // intentional: a level past the table ends the handler with no bonus
    let (Some(&f), Some(&min)) = (F.get(lv), MIN.get(lv)) else { return };
    let Ok(x) = w.actor_mut(a) else { return };
    let v = cast_i32_f32(x.max_sp as f32 * f).max(i32::from(min));
    c.set_var("SPValue", v);
    x.status.sp_skill = x.status.sp_skill.wrapping_add(cast_i16(v));
}

/// Takes the stored `SPValue` back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("SPValue");
    if let Ok(x) = w.actor_mut(a) {
        x.status.sp_skill = x.status.sp_skill.wrapping_sub(cast_i16(v));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{passive_round_trip, run};

    /// lv 2, max_sp 0: max(0, 20) = 20 → sp_skill +20.
    #[test]
    fn max_sp_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 102, pc, pc, 2);
        passive_round_trip(&mut fx, "MaxSPUp", |s| s.sp_skill, 20);
    }

    /// lv 5, max_sp 1000: trunc(1000 * 0.15) = 150 > 60 → +150.
    #[test]
    fn max_sp_up_percent_wins() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.actor_mut(pc) {
            p.max_sp = 1000;
        }
        run(&mut fx, 102, pc, pc, 5);
        passive_round_trip(&mut fx, "MaxSPUp", |s| s.sp_skill, 150);
    }
}
