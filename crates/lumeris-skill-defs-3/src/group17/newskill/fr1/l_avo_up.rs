//! L Avo Up: raises ranged hit and ranged avoid.
//! Registered ids: 114.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::lv;
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::passive;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PC only; passive "LAVOUp" (always active). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_ok() {
        passive(w, s, arg.skill.clone(), "LAVOUp", true, start, end);
    }
}

/// `hit_ranged_skill += 4 + 4 * level`, `avoid_ranged_skill += 2 + 4 * level`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = i32::from(lv(c));
    c.set_var("LAVOUp-HitUp", 4 + 4 * l);
    add_i16(w, a, &[|s| &mut s.hit_ranged_skill], 4 + 4 * l);
    c.set_var("LAVOUp-VoUp", 2 + 4 * l);
    add_i16(w, a, &[|s| &mut s.avoid_ranged_skill], 2 + 4 * l);
}

/// Reverts both stored bonuses (PC only).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if w.pc(a).is_ok() {
        add_i16(w, a, &[|s| &mut s.hit_ranged_skill], c.var("LAVOUp-HitUp").wrapping_neg());
        add_i16(w, a, &[|s| &mut s.avoid_ranged_skill], c.var("LAVOUp-VoUp").wrapping_neg());
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn l_avo_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 114, pc, pc, 2);
        assert_eq!(fx.trace(), [Tr::Apply { name: "LAVOUp".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        let s = st(&fx, pc);
        assert_eq!((s.hit_ranged_skill, s.avoid_ranged_skill), (12, 10));
        additions::remove(fx.w(), pc, "LAVOUp");
        let s = st(&fx, pc);
        assert_eq!((s.hit_ranged_skill, s.avoid_ranged_skill), (0, 0));
        fx.trace();
        proc_only(&mut fx, 114, mob, mob, 2);
        assert!(fx.trace().is_empty());
        fx.check_clean("114");
    }
}
