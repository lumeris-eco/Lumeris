//! Gladiator skill Devil Stance: a toggled stance that moves defense into attack.
//! Registered ids: 2498.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const TOTALS: [i32; 6] = [0, 45, 60, 75, 90, 120];
const ATK: [var_stat::Field; 6] = [
    |s| &mut s.max_atk1_skill,
    |s| &mut s.max_atk2_skill,
    |s| &mut s.max_atk3_skill,
    |s| &mut s.min_atk1_skill,
    |s| &mut s.min_atk2_skill,
    |s| &mut s.min_atk3_skill,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Toggles `"DevilStance"` on the caster, `1000·TOTALS[lv]` ms. RNG: none.
// security: a self skill; the toggle always acts on the caster, so an aimed cast can neither strip nor grant another
// actor's stance.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let d = s;
    if additions::has(w, d, "DevilStance") {
        additions::end_only(w, d, "DevilStance");
        return;
    }
    // a level outside the table does nothing
    let Some(&t) = TOTALS.get(usize::from(lv)) else { return };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "DevilStance", 1000 * t, 1000 * t, beh));
}

/// Moves `D = min(def_add, 300)` from `def_add_skill` to every min/max atk stat (stored), sets the flag, BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor(a) else { return };
    let v = i32::from(x.status.def_add).min(300);
    c.set_var("DevilStance_def", v);
    for f in ATK {
        add(w, a, f, v);
    }
    add(w, a, |s| &mut s.def_add_skill, v.wrapping_neg());
    flag(w, a, BuffFlag::DevilStance, true);
    bc(w, a, true);
}

/// Moves the stored amount back, clears the flag, BC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("DevilStance_def");
    for f in ATK {
        add(w, a, f, v.wrapping_neg());
    }
    add(w, a, |s| &mut s.def_add_skill, v);
    flag(w, a, BuffFlag::DevilStance, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::cast;

    /// lv 1, def_add 400: 300 moves to atk for 45 s; a second cast toggles it off.
    #[test]
    fn devil_stance_lv1_trace_and_toggle() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.def_add = 400;
        }
        assert_eq!(cast(&mut fx, 2498, 1, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DevilStance".into(), target: pc, life: 45000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.max_atk1_skill, a.status.def_add_skill));
        assert_eq!(st(&fx), Ok((300, -300)));
        cast(&mut fx, 2498, 1, pc, pc);
        assert_eq!(st(&fx), Ok((0, 0)));
        assert!(fx.rng_args().is_empty());
    }

    /// Aimed at a mob, the stance still goes on the caster and the mob gets nothing.
    #[test]
    fn devil_stance_aimed_at_another_actor_toggles_the_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2498, 1, pc, mob);
        assert!(additions::has(&fx.t.w, pc, "DevilStance"));
        assert!(!additions::has(&fx.t.w, mob, "DevilStance"));
        fx.trace();
    }
}
