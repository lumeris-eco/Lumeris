//! Druid skill 3268: Cri Avo Down One, lowers the target's critical rate and critical avoidance.
//! Registered ids: 3268.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f64, cast_u16};
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{buff, flags_bc};

const FLAGS: [BuffFlag; 2] = [BuffFlag::CriticalDodgeDown, BuffFlag::CriticalRateDown];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Rolls `can_addition_apply` for "CriAvoDownOne" at rate `25 + 25 * lv`; on success a default buff for 60000 ms.
/// RNG: one `rnd(0, 99)` for the roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the only draw: the debuff roll
    if can_addition_apply(w, s, d, "CriAvoDownOne", 25 + 25 * i32::from(lv)) {
        additions::apply(w, d, buff(arg, "CriAvoDownOne", 60000, start, end));
    }
}

/// `cri_skill -= hit_critical * 0.5` (as i16), `avoid_critical -= avoid_critical * 0.5` (as u16).
// intentional: a PC's status recalculation right after the start recomputes `avoid_critical`, so only the
// `cri_skill` part lasts on PCs
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    let st = &mut x.status;
    let cri = cast_i32_f64(f64::from(st.hit_critical) * 0.5);
    let avo = cast_i32_f64(f64::from(st.avoid_critical) * 0.5);
    c.set_var("Cri_Down", cri);
    st.cri_skill = st.cri_skill.wrapping_sub(cast_i16(cri));
    c.set_var("Cri_Avoid_Down", avo);
    st.avoid_critical = st.avoid_critical.wrapping_sub(cast_u16(avo));
    flags_bc(w, a, &FLAGS, true);
}

/// Gives back both stored amounts and clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        let st = &mut x.status;
        st.cri_skill = st.cri_skill.wrapping_add(cast_i16(c.var("Cri_Down")));
        st.avoid_critical = st.avoid_critical.wrapping_add(cast_u16(c.var("Cri_Avoid_Down")));
    }
    flags_bc(w, a, &FLAGS, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 (rate 50) on the mob with crit 21 / avoid 9: cri -10, avoid -4; reverted at removal.
    #[test]
    fn cri_avo_down_one_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        {
            let st = &mut fx.t.w.actor_mut(mob).expect("mob").status;
            (st.hit_critical, st.avoid_critical) = (21, 9);
        }
        assert_eq!(tc(&mut fx, 3268, 1, pc, Some(mob)), 0);
        fx.script([49]);
        run(&mut fx, 3268, 1, pc, mob);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(core(&mut fx), [apply("CriAvoDownOne", mob, 60000)]);
        let get = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.cri_skill, a.status.avoid_critical));
        assert_eq!(get(&fx), Ok((-10, 5)));
        additions::remove(&mut fx.t.w, mob, "CriAvoDownOne");
        assert_eq!(get(&fx), Ok((0, 9)));
    }
}
