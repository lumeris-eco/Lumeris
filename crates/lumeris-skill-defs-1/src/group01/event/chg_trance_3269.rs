//! Event skill 3269: trance change.
//! Registered ids: 3269.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "ChgTrance" buff on `d` for `10000 * level` ms; the start does nothing (no transform is applied).
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 10000 * i32::from(lv);
    let b = default_buff(arg.skill.clone(), "ChgTrance", lifetime, lifetime, FnBehavior { end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// Clears the trance: a PC gets `trance_id = 0` and, when online, char-info-update is broadcast to its viewers.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    let Ok(pc) = w.pc_mut(a) else { return };
    pc.trance_id = 0;
    if pc.online {
        broadcast(w, EventType::CharInfoUpdate, None, a, true);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[tokio::test(start_paused = true)]
    async fn chg_trance_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 3269).expect("3269 registered");
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.trance_id = 77;
        }
        assert_eq!(fx.cast(e, pc, pc, 2), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ChgTrance".into(), target: pc, life: 20000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.pc(pc).map(|p| p.trance_id), Ok(77));
        fx.t.advance(20_001).await;
        assert_eq!(fx.t.w.pc(pc).map(|p| p.trance_id), Ok(0));
        fx.check_clean("3269");
    }
}
