//! The script skill base: a skill that runs a script for the caster. The script is the caster's dialog run on the
//! script runner; while it runs the caster counts as busy. Skills built on it: Identify, Unlock, Synthese.
//! RNG: none.

use std::future::Future;
use std::pin::Pin;

use lumeris_db::ids::ActorKey;
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::script::runner::start_dialog_raw;
use lumeris_map_core::script::{ScriptCtx, ScriptResult, script_busy};
use lumeris_map_core::world::World;

/// The skill's script: builds the script future from the caster's context.
pub type MakeScript = Box<dyn FnOnce(ScriptCtx) -> Pin<Box<dyn Future<Output = ScriptResult> + Send>>>;

/// Cast check: -59 while the caster's script runs.
pub fn try_cast(w: &World, pc: ActorKey) -> i32 {
    match w.session_of(pc) {
        Some(sid) if script_busy(w, sid) => -59,
        _ => 0,
    }
}

/// Skill body: `arg.d_actor = 0; arg.show_effect = false`, then the script runs
/// for the caster; it clears the busy state when it ends. Returns whether it started.
pub fn proc(w: &mut World, s: ActorKey, arg: &mut SkillArg, make: MakeScript) -> bool {
    arg.d_actor = 0;
    arg.show_effect = false;
    // a caster without a client session runs nothing (the arg writes above still happen)
    let Some(sid) = w.session_of(s) else { return false };
    // a cast that skips `try_cast` (auto-cast, partner) never starts a second script; the running script keeps the
    // client
    if script_busy(w, sid) {
        return false;
    }
    start_dialog_raw(w, sid, s, 0, make);
    true
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};

    use super::*;
    use crate::kit::area::tests::mob_at;

    fn waits() -> MakeScript {
        Box::new(|_ctx| Box::pin(std::future::pending()))
    }

    #[test]
    fn busy_caster_gets_minus_59() {
        let mut t = TestWorld::new();
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        assert_eq!(try_cast(&t.w, pc), 0);
        let mut arg = SkillArg { d_actor: 7, ..SkillArg::default() };
        assert!(t.step(|w| proc(w, pc, &mut arg, waits())));
        assert_eq!((arg.d_actor, arg.show_effect), (0, false));
        assert_eq!(try_cast(&t.w, pc), -59);
        let mut again = SkillArg::default();
        assert!(!t.step(|w| proc(w, pc, &mut again, waits())));
    }

    #[test]
    fn finished_script_frees_the_caster() {
        let mut t = TestWorld::new();
        let (_, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
        let mut arg = SkillArg::default();
        assert!(t.step(|w| proc(w, pc, &mut arg, Box::new(|_ctx| Box::pin(async { Ok(()) })))));
        assert_eq!(try_cast(&t.w, pc), 0);
    }

    #[test]
    fn non_pc_caster_runs_nothing() {
        let mut t = TestWorld::new();
        let mob = mob_at(&mut t.w, 10050, 10050);
        let mut arg = SkillArg { d_actor: 7, ..SkillArg::default() };
        assert!(!proc(&mut t.w, mob, &mut arg, waits()));
        assert_eq!((arg.d_actor, arg.show_effect), (0, false));
    }
}
