//! Monster skill 7754: a regeneration buff for mobs around the caster.
//! Registered ids: 7754.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every mob within 200 of the caster (caster included) gets the "MobHolyfeather" buff for 12000 ms, ticking
/// every 3000 ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in area::area(w, s, 200, true) {
        if w.resolve(act).is_some_and(|a| a.actor.actor_type() == ActorType::Mob) {
            let beh = FnBehavior { start: Some(buff_change), end: Some(buff_change), update: Some(update), ..Default::default() };
            additions::apply(w, act, default_buff(arg.skill.clone(), "MobHolyfeather", 12000, 3000, beh));
        }
    }
}

/// Broadcasts `BuffChange` on start and end.
fn buff_change(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Each tick: `hp += 800` unless `NoRegen`, capped at `max_hp`; `HpmpspUpdate` is broadcast either way.
fn update(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    if !x.buff.test(BuffFlag::NoRegen) {
        x.hp = x.hp.saturating_add(800);
    }
    x.hp = x.hp.min(x.max_hp);
    broadcast(w, EventType::HpmpspUpdate, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    fn hp(fx: &SkillFixture, k: ActorKey) -> u32 {
        fx.t.w.actor(k).map_or(0, |a| a.hp)
    }

    /// Only the caster mob (PC and partner are not mobs): 12000 ms; the timer (due 0, period 3000) heals 800 at 0, 3,
    /// 6 and 9 s, the 12 s tick ends it.
    #[tokio::test(start_paused = true)]
    async fn mob_holyfeather_trace_and_ticks() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.hp, a.max_hp) = (100, 5000);
        }
        fx.script([]);
        cast(&mut fx, 7754, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobHolyfeather".into(), target: mob, life: 12000 }]);
        fx.t.advance(0).await;
        assert_eq!(hp(&fx, mob), 900);
        fx.t.advance(12_001).await;
        assert_eq!(hp(&fx, mob), 3300);
        assert!(adds(&fx, mob).is_empty());
        assert!(adds(&fx, pc).is_empty());
        fx.check_clean("7754");
    }

    /// NoRegen blocks the heal; HP is still capped at max HP.
    #[tokio::test(start_paused = true)]
    async fn mob_holyfeather_no_regen_and_cap() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let other = mob_at(&mut fx, 10150, 10150);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.buff.set(BuffFlag::NoRegen, true);
            a.hp = 100;
        }
        if let Ok(a) = fx.t.w.actor_mut(other) {
            a.hp = 900;
        }
        fx.script([]);
        cast(&mut fx, 7754, mob, pc, 1);
        fx.t.advance(3_000).await;
        assert_eq!((hp(&fx, mob), hp(&fx, other)), (100, 1000));
    }
}
