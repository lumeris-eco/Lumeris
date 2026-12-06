//! Min Cri Rate Up: a passive +5 critical rate.
//! Registered ids: 1508.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::prelude::*;

use crate::sunflower::passive_str::{add, apply_passive};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the passive "MinCriRateUp" to the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "MinCriRateUp", start, end);
}

/// Stores 5 in "MinCriRateUp" and adds 5 to `cri_skill`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("MinCriRateUp", 5);
    add(w, a, |s| &mut s.cri_skill, 5);
}

/// Takes the stored "MinCriRateUp" (as i16) back off `cri_skill`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.cri_skill, cast_i16(c.var("MinCriRateUp")).wrapping_neg());
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, try_};

    /// +5 crit with the stored value 5; a second cast ends (-5) then starts (+5), net +5.
    #[test]
    fn min_cri_rate_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let cri = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| a.status.cri_skill).expect("pc");
        let before = cri(&fx);
        assert_eq!(try_(&mut fx, 1508, pc, Some(pc)), 0);
        run(&mut fx, 1508, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MinCriRateUp".into(), target: pc, life: 0 }]);
        assert_eq!(cri(&fx), before + 5);
        assert_eq!(additions::variable(&fx.t.w, pc, "MinCriRateUp", "MinCriRateUp"), Some(5));
        run(&mut fx, 1508, pc, pc, 1);
        assert_eq!(cri(&fx), before + 5);
        additions::remove(&mut fx.t.w, pc, "MinCriRateUp");
        assert_eq!(cri(&fx), before);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("1508");
    }
}
