//! Event skill 10500: heroes' protection (area buff).
//! Registered ids: 10500.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

const NAME: &str = "HeroesProtection";

/// Returns -30 while the caster has the buff.
// The client shows -30 as "previous skill delay".
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, NAME) { -30 } else { 0 }
}

/// Every PC within 250 of the caster (self included) without the buff gets it for 180000 ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for i in area::area(w, s, 250, true) {
        if w.resolve(i).is_none_or(|a| a.actor.actor_type() != ActorType::Pc) || additions::has(w, i, NAME) {
            continue;
        }
        let b = default_buff(arg.skill.clone(), NAME, 180000, 180000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
        additions::apply(w, i, b);
    }
}

fn champ(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::StateOfMonsterKillerChamp, on);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Sets the monster-killer champion flag.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    champ(w, a, true);
}

/// Clears the monster-killer champion flag.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    champ(w, a, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 10500).expect("10500 registered")
    }

    fn champ_on(fx: &SkillFixture, k: ActorKey) -> bool {
        fx.t.w.actor(k).is_ok_and(|a| a.buff.test(BuffFlag::StateOfMonsterKillerChamp))
    }

    /// Only the PC in range gets the 180 s buff (the mob and partner do not); the flag drops at expiry.
    #[tokio::test(start_paused = true)]
    async fn heroes_protection_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, e) = (fx.pc, entry());
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: NAME.into(), target: pc, life: 180000 }]);
        assert!(fx.rng_args().is_empty());
        assert!(champ_on(&fx, pc));
        fx.t.advance(180_001).await;
        assert!(!champ_on(&fx, pc));
        fx.check_clean("10500");
    }

    #[test]
    fn heroes_protection_try_cast_minus_30_while_active() {
        let mut fx = SkillFixture::new();
        let (pc, e) = (fx.pc, entry());
        fx.cast(e, pc, pc, 1);
        assert_eq!(fx.cast(e, pc, pc, 1), -30);
    }
}
