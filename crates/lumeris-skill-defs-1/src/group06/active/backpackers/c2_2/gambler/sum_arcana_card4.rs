//! Gambler skill: arcana card 4 (the queen heals the caster).
//! Registered ids: 2434.

use std::any::Any;
use std::sync::Arc;

use lumeris_db::mob::AiMode;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Class, concrete::default_buff};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::summon::delete_slave;
use lumeris_skill::mob_ai::set_mode;
use lumeris_skill::prelude::*;

/// End handler of the summon buffs of this group ("SumArcanaCardBuff", "MarioCtrlBuff", "EnemyCharmingBuff"):
/// clears the mob's tasks and deletes it. The mob is in no slave list, so it leaves the world.
pub(crate) struct MobOwner {
    pub mob: ActorKey,
}

impl Behavior for MobOwner {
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

/// Spawns `mob_id` at the caster's position plus `rnd(1, 11)` on each axis (move range 2500, master `s`), then
/// sets its AI mode.
/// RNG: two `rnd(1, 11)` draws (raw 16-bit offsets), drawn even when the spawn fails.
pub(crate) fn spawn_card(w: &mut World, s: ActorKey, mob_id: u32, mode: AiMode) -> Option<ActorKey> {
    let (map_id, x, y) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y))?;
    let x = cast_i16(i32::from(x) + w.rnd(1, 11)); // x offset
    let y = cast_i16(i32::from(y) + w.rnd(1, 11)); // y offset
    // a failed spawn ends the skill here
    let mob = spawn_mob(w, map_id, mob_id, x, y, 2500, Some(s))?;
    set_mode(w, mob, Arc::new(mode));
    Some(mob)
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Summons the Arcana Queen 10320006 near the caster, puts the 5000 ms "SumArcanaCard" buff on the caster, then
/// the queen heals the caster with `fix_attack_1(mob → s, Holy, -600)`.
/// RNG: the two spawn offsets, then [`fix_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(mob) = spawn_card(w, s, 10320006, AiMode::default()) else { return };
    let mut b = default_buff(arg.skill.clone(), "SumArcanaCard", 5000);
    b.class = Class::Custom("SumArcanaCardBuff");
    b.beh.push(Box::new(MobOwner { mob }));
    additions::apply(w, s, b);
    fix_attack_1(w, mob, s, arg, Element::Holy, -600f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{entry, mob_at};

    /// The fixture data has no mob rows: both offsets are drawn, the spawn fails, nothing else happens.
    #[test]
    fn sum_arcana_card4_spawn_fails() {
        let mut fx = SkillFixture::new();
        fx.script([1, 11]);
        assert_eq!(fx.cast(entry(2434), fx.pc, fx.pc, 1), 0);
        assert_eq!(fx.rng_args(), [(1, 11), (1, 11)]);
        assert!(fx.trace().is_empty());
        fx.check_clean("2434");
    }

    /// The buff's end deletes its card mob (expiry after 5 s).
    #[tokio::test(start_paused = true)]
    async fn sum_arcana_card_buff_end_deletes_mob() {
        let mut fx = SkillFixture::new();
        let (pc, card) = (fx.pc, mob_at(fx.w(), 10200, 10050));
        let mut b = default_buff(None, "SumArcanaCard", 5000);
        b.beh.push(Box::new(MobOwner { mob: card }));
        fx.t.step(|w| additions::apply(w, pc, b));
        assert!(fx.t.w.resolve(card).is_some());
        fx.t.advance(5_001).await;
        assert!(fx.t.w.resolve(card).is_none());
        assert!(!additions::has(&fx.t.w, pc, "SumArcanaCard"));
    }
}
