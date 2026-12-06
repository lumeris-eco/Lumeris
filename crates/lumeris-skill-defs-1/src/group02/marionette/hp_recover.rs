//! Marionette skill 5008: HP recovery while in marionette form.
//! Registered ids: 5008.

use lumeris_map_core::combat::additions::{self, concrete::hp_recovery};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the marionette form of `hp_recovery` to `d` (lifetime `i32::MAX`, period 5000 ms). RNG: none.
// security: only on a PC in marionette form (marionette activation is the only caller). Without a marionette the
// addition would end on its first tick and its end handler would take 15 from hp_recover_skill that its start never
// gave.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(d).map_or(true, |p| p.marionette.is_none()) {
        return;
    }
    let b = hp_recovery(arg.skill.clone(), i32::MAX, 5000, true);
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{run, st};

    /// In marionette form: applies "Marionette_HPRecovery" for `i32::MAX` ms, its start gives hp_recover_skill +15;
    /// intentional: removed with the marionette still on, its end takes nothing back.
    #[test]
    fn hp_recovery_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.marionette = Some(lumeris_db::marionette::Marionette::default());
        }
        run(&mut fx, 5008, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Marionette_HPRecovery".into(), target: pc, life: i32::MAX }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, pc).hp_recover_skill, 15);
        additions::remove(&mut fx.t.w, pc, "Marionette_HPRecovery");
        assert_eq!(st(&fx, pc).hp_recover_skill, 15);
        fx.check_clean("5008");
    }

    /// security: without a marionette nothing is applied, so hp_recover_skill cannot drift to -15.
    #[test]
    fn hp_recovery_without_marionette_does_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 5008, pc, pc, 1);
        assert!(fx.trace().is_empty());
        assert_eq!(st(&fx, pc).hp_recover_skill, 0);
    }
}
