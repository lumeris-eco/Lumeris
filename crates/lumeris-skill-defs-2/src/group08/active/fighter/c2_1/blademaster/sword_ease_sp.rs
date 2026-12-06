//! Blademaster buff that sets the `SwordEaseSp` buff flag.
//! Registered ids: 2237.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "SwordEaseSp" buff on `s` for `30000+30000*level` ms (level of `arg.skill`). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let life = 30000 + 30000 * arg.skill.as_ref().map_or(0, |k| i32::from(k.level));
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "SwordEaseSp", life, life, beh));
}

fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::SwordEaseSp, true);
    bc(w, a);
}

fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::SwordEaseSp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn sword_ease_sp_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 2237, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SwordEaseSp".into(), target: pc, life: 60000 }]);
        assert!(fx.rng_args().is_empty());
        assert!(flag(&fx, pc, BuffFlag::SwordEaseSp));
        fx.t.advance(60_001).await;
        assert!(!flag(&fx, pc, BuffFlag::SwordEaseSp));
        fx.check_clean("2237");
    }
}
