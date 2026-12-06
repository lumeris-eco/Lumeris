//! Energy Excess: a passive the cast pipeline reads for its MP surcharge and gain.
//! Registered ids: 401.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group17::newskill::fl2_1::a_storm_sword::passive;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Passive "EnergyExcess" on the caster; the cast pipeline reads `t_int["EnergyExcess"]` for the MP surcharge and
/// gain. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, s, arg.skill.clone(), "EnergyExcess", true, start, end);
}

/// `t_int["EnergyExcess"] = level` for a PC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = i32::from(lv(c));
    if let Ok(p) = w.pc_mut(a) {
        p.t_int["EnergyExcess"] = v;
    }
}

/// Sets `t_int["EnergyExcess"]` to 0, then removes the key.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(p) = w.pc_mut(a) {
        p.t_int["EnergyExcess"] = 0;
        p.t_int.remove("EnergyExcess");
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    #[test]
    fn energy_excess_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 401, pc, pc, 3).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "EnergyExcess".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.pc(pc).map(|p| p.t_int["EnergyExcess"]), Ok(3));
        additions::remove(fx.w(), pc, "EnergyExcess");
        assert!(!fx.t.w.pc(pc).expect("pc").t_int.contains_key("EnergyExcess"));
        fx.check_clean("401");
    }
}
