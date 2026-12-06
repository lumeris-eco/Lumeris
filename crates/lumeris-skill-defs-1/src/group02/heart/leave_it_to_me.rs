//! H.E.ART skill 10104: Leave It To Me, a self attack and magic attack buff.
//! Registered ids: 10104.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_skill::kit::{default_buff, heart};
use lumeris_skill::prelude::*;

const EP_COST: i32 = 30;

/// Needs 30 engage points and opens the orb session (`heart::try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    heart::try_cast(w, s, arg, EP_COST)
}

/// Closes the orb session, spends the EP and fires with the orb level (`heart::proc`).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    heart::proc(w, s, d, arg, lv, EP_COST, fire);
}

/// `factor = min(1.0 * orb, 1.0)`; `atk = (max_atk1 * factor) as i32` and `matk = (max_matk * factor) as i32` are
/// taken now; the self buff "LeaveItToMe" for 10000 ms adds them to min/max atk1 and min/max matk. RNG: none.
// intentional: the adds are narrowed to i16 and wrap on a high atk, which the client shows
fn fire(w: &mut World, caster: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, orbs: i32) {
    let factor = (1.0f32 * orbs as f32).min(1.0f32);
    let Ok(st) = w.actor(caster).map(|a| (a.status.max_atk1, a.status.max_matk)) else { return };
    let atk = cast_i32_f32(f32::from(st.0) * factor);
    let matk = cast_i32_f32(f32::from(st.1) * factor);
    let mut b = default_buff(arg.skill.clone(), "LeaveItToMe", 10000, 10000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    b.core.set_var("atk", atk);
    b.core.set_var("matk", matk);
    additions::apply(w, caster, b);
}

fn add(w: &mut World, a: ActorKey, c: &AdditionCore, sign: i16) {
    let (atk, matk) = (cast_i16(c.var("atk")).wrapping_mul(sign), cast_i16(c.var("matk")).wrapping_mul(sign));
    if let Ok(x) = w.actor_mut(a) {
        let s = &mut x.status;
        s.min_atk1_skill = s.min_atk1_skill.wrapping_add(atk);
        s.max_atk1_skill = s.max_atk1_skill.wrapping_add(atk);
        s.min_matk_skill = s.min_matk_skill.wrapping_add(matk);
        s.max_matk_skill = s.max_matk_skill.wrapping_add(matk);
    }
}

fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, c, 1);
}

fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, c, -1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{run, st};
    use crate::group02::heart::heart_skill_base::tests::{ep, heart_fail_paths, one_orb};

    #[test]
    fn leave_it_to_me_fail_paths() {
        heart_fail_paths(10104, 30);
    }

    /// One orb, max_atk1 120 and max_matk 80 when fired: factor 1 → atk1 min/max +120, matk min/max +80.
    #[tokio::test(start_paused = true)]
    async fn leave_it_to_me_one_orb_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        one_orb(&mut fx, 10104, 30);
        fx.trace();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.max_atk1 = 120;
            a.status.max_matk = 80;
        }
        run(&mut fx, 10104, pc, pc, 1);
        assert_eq!(ep(&fx), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "LeaveItToMe".into(), target: pc, life: 10000 }]);
        let s = st(&fx, pc);
        assert_eq!([s.min_atk1_skill, s.max_atk1_skill, s.min_matk_skill, s.max_matk_skill], [120, 120, 80, 80]);
        fx.t.advance(10_001).await;
        let s = st(&fx, pc);
        assert_eq!([s.min_atk1_skill, s.max_atk1_skill, s.min_matk_skill, s.max_matk_skill], [0; 4]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("10104");
    }
}
