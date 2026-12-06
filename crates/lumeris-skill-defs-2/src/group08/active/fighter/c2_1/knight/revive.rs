//! Knight buff that gives the target a chance to revive on death.
//! Registered ids: 2061, 6424, 6425.

use lumeris_db::actor::Actor;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _skill_lv: i32) -> i32 {
    0
}

/// Puts the `30000*lv` ms "Revive" buff on the owner for a PET caster, else on `d`.
/// RNG: none.
// a PET without an owner does nothing
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, skill_lv: i32) {
    let life = 30000 * i32::from(lv);
    let target = match w.resolve(s).map(|a| &a.actor) {
        Some(Actor::Pet(p)) => p.owner_pc,
        _ => Some(d),
    };
    let Some(target) = target else { return };
    let mut b = default_buff(arg.skill.clone(), "Revive", life, life, FnBehavior::default());
    b.beh = vec![Box::new(ReviveBeh { skill_lv })];
    additions::apply(w, target, b);
}

/// The handlers of one `Revive` instance (its fixed `skill_lv`; 0 uses the cast level).
struct ReviveBeh {
    skill_lv: i32,
}

impl ReviveBeh {
    fn level(&self, c: &AdditionCore) -> i32 {
        if self.skill_lv == 0 { i32::from(lv(c)) } else { self.skill_lv }
    }
}

impl Behavior for ReviveBeh {
    /// `auto_revive_rate += 10*L` (as i16).
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let v = cast_i16(10 * self.level(c));
        if let Ok(x) = w.actor_mut(a) {
            x.status.auto_revive_rate = x.status.auto_revive_rate.wrapping_add(v);
        }
    }

    /// Removes the same amount.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let v = cast_i16(10 * self.level(c));
        if let Ok(x) = w.actor_mut(a) {
            x.status.auto_revive_rate = x.status.auto_revive_rate.wrapping_sub(v);
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// 2061 lv 2: 60 s, +20 revive rate.
    #[tokio::test(start_paused = true)]
    async fn revive_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 2061, pc, pc, 2);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Revive".into(), target: pc, life: 60000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, pc).auto_revive_rate, 20);
        fx.t.advance(60_001).await;
        assert_eq!(st(&fx, pc).auto_revive_rate, 0);
    }

    /// 6425 (`Revive(5)`): the fixed level decides the rate, the cast level the lifetime.
    #[test]
    fn revive_fixed_level_variant() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 6425, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Revive".into(), target: pc, life: 30000 }]);
        assert_eq!(st(&fx, pc).auto_revive_rate, 50);
    }
}
