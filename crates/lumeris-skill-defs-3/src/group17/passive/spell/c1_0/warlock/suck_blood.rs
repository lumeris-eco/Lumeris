//! Suck Blood: physical attacks drain HP.
//! Registered ids: 8456.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group17::newskill::fl2_1::a_storm_sword::passive;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Passive "SuckBlood" applied to **d** (the PC itself on a passive proc). Its value scales the physical attack
/// drain. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, d, arg.skill.clone(), "SuckBlood", true, start, end);
}

/// `t_int["SuckBlood"] = level` for a PC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = i32::from(lv(c));
    if let Ok(p) = w.pc_mut(a) {
        p.t_int["SuckBlood"] = v;
    }
}

/// `t_int["SuckBlood"] = 0` (the key is kept).
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(p) = w.pc_mut(a) {
        p.t_int["SuckBlood"] = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    #[test]
    fn suck_blood_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 8456, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SuckBlood".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.pc(pc).map(|p| p.t_int["SuckBlood"]), Ok(1));
        additions::remove(fx.w(), pc, "SuckBlood");
        let p = fx.t.w.pc(pc).expect("pc");
        assert!(p.t_int.contains_key("SuckBlood") && p.t_int["SuckBlood"] == 0);
        fx.check_clean("8456");
    }
}
