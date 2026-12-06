//! WeaCreUp: a passive that adds 15 critical rate.
//! Registered ids: 1500.

use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive `"WeaCreUp"` to the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut b = default_passive_skill(arg.skill.clone(), "WeaCreUp", true);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, s, b);
}

/// `cri_skill` +15.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.cri_skill = x.status.cri_skill.wrapping_add(15);
    }
}

/// `cri_skill` -15.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.cri_skill = x.status.cri_skill.wrapping_sub(15);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[test]
    fn wea_cre_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 1500).expect("1500 registered");
        let pc = fx.pc;
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "WeaCreUp".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.cri_skill), Ok(15));
        additions::remove(fx.w(), pc, "WeaCreUp");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.cri_skill), Ok(0));
        fx.check_clean("1500");
    }
}
