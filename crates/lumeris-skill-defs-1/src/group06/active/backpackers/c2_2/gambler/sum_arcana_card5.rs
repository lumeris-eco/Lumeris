//! Gambler skill: arcana card 5 (the king confuses nearby enemies).
//! Registered ids: 2435.

use std::any::Any;

use lumeris_db::mob::AiMode;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Class, concrete::confuse, concrete::default_buff_period};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_map_core::events::{EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::area::area;
use lumeris_skill::kit::summon::delete_slave;
use lumeris_skill::prelude::*;

use super::sum_arcana_card4::spawn_card;

/// State of the "SumArcanaCard" buff (period 6000 ms): the card mob and a clone of the cast's `SkillArg`.
struct King {
    mob: ActorKey,
    arg: SkillArg,
}

impl King {
    /// Confuse (3000 ms) at rate 60 on the valid targets within 600 of the card, then the SKILL event with the cloned
    /// arg from the holder.
    /// RNG: one `rnd(0, 99)` per valid target (`can_addition_apply_default`).
    fn pulse(&mut self, w: &mut World, a: ActorKey) {
        for act in area(w, self.mob, 600, false) {
            if check_valid_attack_target(w, a, act) && can_addition_apply_default(w, a, act, DefaultAdditions::Confuse, 60) {
                // the confuse roll passed
                let b = confuse(w, self.arg.skill.clone(), act, 3000);
                additions::apply(w, act, b);
            }
        }
        let ev = MapEventArgs::Skill(Box::new(self.arg.clone()));
        broadcast(w, EventType::Skill, Some(&ev), a, false);
    }
}

impl Behavior for King {
    /// The first pulse fires at once.
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        self.pulse(w, a);
    }
    fn update(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        self.pulse(w, a);
    }
    /// Clears the card mob's tasks and deletes it.
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        delete_slave(w, a, self.mob);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Summons the Arcana King 10330006 near the caster (AI mode with `event_attacking_skill_rate = 0`), then puts the
/// 12000 ms "SumArcanaCard" buff with period 6000 on the caster: 3 pulses (start, first tick at once, t = 6000);
/// the mob is deleted at the end.
/// RNG: the two spawn offsets, then [pulse draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mode = AiMode { event_attacking_skill_rate: 0, ..AiMode::default() };
    let Some(mob) = spawn_card(w, s, 10330006, mode) else { return };
    let mut b = default_buff_period(arg.skill.clone(), "SumArcanaCard", 12000, 6000);
    b.class = Class::Custom("SumArcanaCardBuff");
    b.beh.push(Box::new(King { mob, arg: arg.partial_clone() }));
    additions::apply(w, s, b);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{entry, mob_at};

    #[test]
    fn sum_arcana_card5_spawn_fails() {
        let mut fx = SkillFixture::new();
        fx.script([5, 6]);
        assert_eq!(fx.cast(entry(2435), fx.pc, fx.pc, 1), 0);
        assert_eq!(fx.rng_args(), [(1, 11), (1, 11)]);
        assert!(fx.trace().is_empty());
    }

    /// Three pulses (start, first tick, 6000 ms), one Confuse roll each on the fixture mob next to the card; the card
    /// is deleted at 12000 ms.
    #[tokio::test(start_paused = true)]
    async fn sum_arcana_card5_three_pulses() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let card = mob_at(fx.w(), 10250, 10050);
        fx.script([60, 60, 60]);
        let arg = fx.arg(2435, 1, pc, pc);
        let mut b = default_buff_period(None, "SumArcanaCard", 12000, 6000);
        b.beh.push(Box::new(King { mob: card, arg }));
        fx.t.step(|w| additions::apply(w, pc, b));
        fx.t.advance(1).await;
        assert_eq!(fx.t.w.rng_test.args(), [(0, 99), (0, 99)]);
        fx.t.advance(6_000).await;
        assert_eq!(fx.rng_args(), [(0, 99); 3]);
        fx.t.advance(6_000).await;
        assert!(fx.t.w.resolve(card).is_none());
        assert!(fx.t.w.resolve(mob).is_some());
    }
}
