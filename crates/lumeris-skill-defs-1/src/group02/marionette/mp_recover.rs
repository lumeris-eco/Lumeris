//! Marionette skill 5010: MP recovery while in marionette form.
//! Registered ids: 5010.

use lumeris_map_core::combat::additions::{self, concrete::mp_recovery};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the marionette form of `mp_recovery` to `d` (lifetime `i32::MAX`, period 5000 ms). RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = mp_recovery(arg.skill.clone(), i32::MAX, 5000, true);
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// Applies "Marionette_MPRecovery" for `i32::MAX` ms on `d`.
    #[test]
    fn mp_recovery_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 5010, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Marionette_MPRecovery".into(), target: pc, life: i32::MAX }]);
        assert!(fx.rng_args().is_empty());
        additions::remove(&mut fx.t.w, pc, "Marionette_MPRecovery");
        fx.check_clean("5010");
    }
}
