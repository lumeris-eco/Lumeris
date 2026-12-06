//! Event skill 9224: kyrie (blocks hits); not usable by mobs.
//! Registered ids: 9224.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::l10n::{fmt_net, strings};
use lumeris_map_core::social::chat::send_system_text;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Level is forced to 5, then the 12 s "MobKyrie" buff goes on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, d, default_buff(arg.skill.clone(), "MobKyrie", 12000, 12000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
}

/// Sets `MobKyrie` to the number of blocked hits for the skill's own level; a PC is told skill-status-enter.
// A skill level above 5 is clamped to the level-5 entry of `TIMES`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    const TIMES: [i32; 6] = [0, 5, 5, 6, 6, 7];
    let lv = c.skill.as_ref().map_or(0, |s| usize::from(s.level)).min(5);
    c.set_var("MobKyrie", TIMES[lv]);
    status_text(w, a, c, strings().skill_status_enter);
}

/// A PC is told skill-status-leave.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    status_text(w, a, c, strings().skill_status_leave);
}

fn status_text(w: &mut World, a: ActorKey, c: &AdditionCore, tpl: Option<&str>) {
    if w.pc(a).is_err() {
        return;
    }
    let name = c.skill.as_ref().map(|s| s.data.name.clone()).unwrap_or_default();
    let (Some(sid), Some(text)) = (w.session_of(a), tpl.and_then(|t| fmt_net(t, &[&name]))) else { return };
    send_system_text(w, sid, &text);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[tokio::test(start_paused = true)]
    async fn kyrie_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 9224).expect("9224 registered");
        let pc = fx.pc;
        let mut arg = fx.arg(9224, 3, pc, pc);
        arg.skill = Some(lumeris_db::skill::Skill { level: 3, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 3));
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobKyrie".into(), target: pc, life: 12000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, pc, "MobKyrie", "MobKyrie"), Some(6));
        fx.t.advance(12_001).await;
        assert!(!additions::has(&fx.t.w, pc, "MobKyrie"));
        fx.check_clean("9224");
    }

    /// Level 9 is clamped to the level-5 value.
    #[test]
    fn kyrie_level_above_5_clamped() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut arg = fx.arg(9224, 9, pc, pc);
        arg.skill = Some(lumeris_db::skill::Skill { level: 9, ..arg.skill.unwrap_or_default() });
        let e = ROWS.iter().find(|e| e.id == 9224).expect("9224 registered");
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 9));
        assert_eq!(additions::variable(&fx.t.w, pc, "MobKyrie", "MobKyrie"), Some(7));
    }
}
