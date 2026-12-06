//! Identify: runs the identify script event.
//! Registered ids: 903.

use lumeris_map_core::script::skill_event::skill_identify;
use lumeris_skill::kit::skill_event;
use lumeris_skill::prelude::*;

/// -59 while the caster's script runs.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    skill_event::try_cast(w, s)
}

/// Runs `skill_identify` for the PC through `skill_event::proc`.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    skill_event::proc(w, s, arg, Box::new(|mut ctx| Box::pin(async move { skill_identify(&mut ctx).await })));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group01::reg::ROWS;

    #[test]
    fn identify_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 903).expect("903 registered");
        let pc = fx.pc;
        let mut arg = fx.arg(903, 1, pc, pc);
        arg.d_actor = 7;
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert_eq!((arg.d_actor, arg.show_effect), (0, false));
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
    }
}
