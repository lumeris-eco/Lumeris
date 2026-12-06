//! Assassin skill Cloaking: makes the caster transparent at an SP cost.
//! Registered ids: 2043.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::MotionType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "Cloaking" buff (3600000 ms) with a periodic `update` on s. RNG: none.
// intentional: the update period equals the lifetime, so `update` runs once (SP -1)
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "Cloaking", 3_600_000, 3_600_000, beh));
}

fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Transparent, true);
    bc(w, a);
}

fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Transparent, false);
    bc(w, a);
}

/// A PC with SP that is not sitting pays SP -1 and gets hpmpsp-update; otherwise the buff ends.
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(p) = w.pc(a) else { return };
    if p.sp > 0 && p.motion != MotionType::SIT {
        if let Ok(x) = w.actor_mut(a) {
            x.sp -= 1;
        }
        broadcast(w, EventType::HpmpspUpdate, None, a, true);
    } else {
        additions::end_self(w, a, c, end);
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn cloaking_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 2043, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Cloaking".into(), target: pc, life: 3_600_000 }]);
        assert!(fx.rng_args().is_empty());
        assert!(flag(&fx, pc, BuffFlag::Transparent));
    }

    /// `update` runs once per lifetime period, so a 1 h cloak costs one SP.
    #[tokio::test(start_paused = true)]
    async fn cloaking_single_on_update() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").sp = 10;
        proc_only(&mut fx, 2043, pc, pc, 1);
        fx.t.advance(60_000).await;
        assert_eq!(fx.t.w.actor(pc).expect("pc").sp, 9);
        assert!(additions::has(&fx.t.w, pc, "Cloaking"));
    }
}
