//! Command skill 2361: can stop the target's HP/MP/SP regeneration.
//! Registered ids: 2361.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash;

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// `rnd(0, 99) < 25*lv` puts the "SealHMSp" buff on `d` for `1000*lv` ms (sets `NoRegen`, no buff broadcast).
/// RNG: one `rnd(0, 99)` roll.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 1000 * i32::from(lv);
    if w.rnd(0, 99) < 25 * i32::from(lv) {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "SealHMSp", lifetime, lifetime, beh));
    }
}

/// Sets `NoRegen`.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::NoRegen, true);
    }
}

/// Clears `NoRegen`.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::NoRegen, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 2: draw 49 < 50 seals regen for 2000 ms; it ends.
    #[tokio::test(start_paused = true)]
    async fn seal_hm_sp_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([49]);
        let mob = fx.mob;
        assert_eq!(fx.cast(entry(2361), fx.pc, mob, 2), 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SealHMSp".into(), target: mob, life: 2000 }]);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.buff.test(BuffFlag::NoRegen)), Ok(true));
        fx.t.advance(2_001).await;
        assert_eq!(fx.t.w.actor(mob).map(|a| a.buff.test(BuffFlag::NoRegen)), Ok(false));
    }

    /// Draw 50 at lv 2 misses.
    #[test]
    fn seal_hm_sp_miss() {
        let mut fx = SkillFixture::new();
        fx.script([50]);
        assert_eq!(fx.cast(entry(2361), fx.pc, fx.mob, 2), 0);
        assert!(fx.trace().is_empty());
    }
}
