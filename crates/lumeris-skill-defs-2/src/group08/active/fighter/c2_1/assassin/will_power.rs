//! Assassin skill WillPower: may dispel each of the caster's own additions.
//! Registered ids: 2062.

use lumeris_map_core::combat::additions::{self, BaseKind, Buff};
use lumeris_skill::prelude::*;

const RATE: [i32; 6] = [0, 30, 50, 30, 50, 60];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each of the caster's additions in key order, `rnd_max(100) < rate` marks it and ends it when activated. An
/// activated non-passive addition removes itself when it ends; that stops the dispel at once, and no other entry is
/// removed. Otherwise every marked entry is detached after the loop, without running its end.
/// RNG: one `rnd_max(100)` draw per entry, until the first self-removing end.
// intentional: the dispel stops at the first self-removing end; later entries get no draw
// A non-PC caster dispels its own additions the same way.
// Level 6 is past the rate table: nothing happens, no draw.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    let Some(&rate) = RATE.get(usize::from(lv)) else { return };
    let Some(keys) = w.resolve(s).map(|a| a.actor.status.additions.keys().map(str::to_owned).collect::<Vec<_>>())
    else {
        return;
    };
    let mut hit = Vec::new();
    for k in keys {
        if w.rnd_max(100) >= rate {
            continue;
        }
        let info = additions::get(w, s, &k).map(|b| (b.core.activated, b.core.kind));
        hit.push(k.clone());
        let Some((true, kind)) = info else { continue };
        additions::end_only(w, s, &k);
        if kind != BaseKind::Passive {
            return;
        }
        let b = w.actor_mut(s).ok().and_then(|a| a.status.additions.get_mut(&k)?.as_any_mut().downcast_mut::<Buff>());
        if let Some(b) = b {
            b.core.activated = false;
        }
    }
    for k in hit {
        additions::detach(w, s, &k);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::FnBehavior;
    use lumeris_map_core::combat::additions::concrete::default_passive_skill;
    use lumeris_skill::kit::default_buff;

    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    fn buff(fx: &mut SkillFixture, name: &str) {
        let pc = fx.pc;
        fx.t.step(|w| additions::apply(w, pc, default_buff(None, name, 60000, 60000, FnBehavior::default())));
    }

    /// lv 1 (rate 30): X1 misses (50), X2 hits (10) and ends itself → the loop stops, X3 gets no draw.
    #[tokio::test(start_paused = true)]
    async fn will_power_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([50, 10]);
        let pc = fx.pc;
        for n in ["X1", "X2", "X3"] {
            buff(&mut fx, n);
        }
        fx.trace();
        proc_only(&mut fx, 2062, pc, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 100), (0, 100)]);
        let has = |n| additions::has(&fx.t.w, pc, n);
        assert_eq!((has("X1"), has("X2"), has("X3")), (true, false, true));
    }

    /// A hit on an activated passive ends it and the loop goes on; the marked passive is removed after the loop.
    #[test]
    fn will_power_passive_continues() {
        let mut fx = SkillFixture::new();
        fx.script([0, 99]);
        let pc = fx.pc;
        fx.t.step(|w| additions::apply(w, pc, default_passive_skill(None, "P", true)));
        buff(&mut fx, "X1");
        fx.trace();
        proc_only(&mut fx, 2062, pc, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 100), (0, 100)]);
        assert!(!additions::has(&fx.t.w, pc, "P"));
        assert!(additions::has(&fx.t.w, pc, "X1"));
    }

    /// Level 6 is past the rate table: no draw, nothing removed.
    #[test]
    fn will_power_lv6_no_effect() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        buff(&mut fx, "X1");
        proc_only(&mut fx, 2062, pc, pc, 6);
        assert!(fx.rng_args().is_empty());
        assert!(additions::has(&fx.t.w, pc, "X1"));
    }
}
