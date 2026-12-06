//! MaxMPUp: a passive max MP bonus.
//! Registered ids: 101.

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

/// Always-active passive "MaxMPUp". RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "MaxMPUp", true, start, end);
}

/// `v = max(trunc(max_mp * F[lv]), MIN[lv])`, `mp_skill += v as i16`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(level(c));
    // intentional: a level past the table ends the handler with no bonus
    let (Some(&f), Some(&min)) = (F.get(lv), MIN.get(lv)) else { return };
    let Ok(x) = w.actor_mut(a) else { return };
    let v = cast_i32_f32(x.max_mp as f32 * f).max(i32::from(min));
    c.set_var("MPValue", v);
    x.status.mp_skill = x.status.mp_skill.wrapping_add(cast_i16(v));
}

/// Takes the stored `MPValue` back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("MPValue");
    if let Ok(x) = w.actor_mut(a) {
        x.status.mp_skill = x.status.mp_skill.wrapping_sub(cast_i16(v));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{passive_round_trip, run};

    /// lv 5, max_mp 0: max(0, 60) = 60 → mp_skill +60.
    #[test]
    fn max_mp_up_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 101, pc, pc, 5);
        passive_round_trip(&mut fx, "MaxMPUp", |s| s.mp_skill, 60);
    }

    /// lv 4, max_mp 1000: trunc(1000 * 0.10) = 100 > 40 → +100.
    #[test]
    fn max_mp_up_percent_wins() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.actor_mut(pc) {
            p.max_mp = 1000;
        }
        run(&mut fx, 101, pc, pc, 4);
        passive_round_trip(&mut fx, "MaxMPUp", |s| s.mp_skill, 100);
    }
}
