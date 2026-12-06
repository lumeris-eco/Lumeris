//! Alchemist skill 3096: a time bomb on the caster that explodes where it was set.
//! Registered ids: 3096.

use std::any::Any;

use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Class, concrete::default_buff};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{count_item, take_item};
use lumeris_skill::kit::{area, ground};
use lumeris_skill::prelude::*;

const BOMB: u32 = 10022307;

/// Takes one time bomb and returns 0; -12 without one.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if count_item(w, s, BOMB) > 0 {
        take_item(w, s, BOMB, 1);
        return 0;
    }
    -12
}

/// Puts a [`DelayTrapBuff`] with a copy of the arg on the caster for `2000 + 2000 * lv` ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut b = default_buff(arg.skill.clone(), "DelayTrap", 2000 + 2000 * i32::from(lv));
    b.class = Class::Custom("DelayTrapBuff");
    b.beh.push(Box::new(DelayTrapBuff { arg: arg.partial_clone(), x: 0, y: 0 }));
    additions::apply(w, s, b);
}

/// The bomb buff: remembers where it was set and explodes there when it ends.
struct DelayTrapBuff {
    arg: SkillArg,
    x: i16,
    y: i16,
}

impl Behavior for DelayTrapBuff {
    /// Remembers the holder's position.
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if let Some(m) = w.resolve(a) {
            (self.x, self.y) = (m.actor.x, m.actor.y);
        }
    }

    /// On expiry or any removal: the valid attack targets within 150 of the saved spot (`area::targets_xy`);
    /// `k = (1.0 + 1.0 * lv) * (1 / count)`; `physical_attack_2(list, k)` with the copied arg; SKILL broadcast
    /// including self. RNG: [`physical_attack_2` draws].
    // intentional: a re-cast or the clear on death detonates the old charge
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
        let list = area::targets_xy(w, a, self.x, self.y, 150);
        // intentional: f32 reciprocal multiply, not a division (the results can differ in the last bit); 0 targets
        // give +inf, which an empty list never uses
        let factor = (1.0f32 + 1.0f32 * lv) * (1f32 / list.len() as f32);
        let element = w.resolve(a).map_or(Element::Neutral, |m| m.actor.weapon_element());
        physical_attack_2(w, a, &list, &mut self.arg, element, factor);
        ground::send_skill(w, a, &self.arg, true);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 (`proc`): "DelayTrap" for 4000 ms on the PC; at expiry the mob near the start spot takes a physical hit
    /// of k `2.0 * (1/1)`.
    #[tokio::test(start_paused = true)]
    async fn delay_trap_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        let e = entry(3096);
        let mut a = arg(&fx, 3096, 1, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut a, 1));
        assert_eq!(fx.trace(), [apply("DelayTrap", pc, 4000)]);
        fx.t.advance(4001).await;
        assert!(!additions::has(&fx.t.w, pc, "DelayTrap"));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Area { center: PC_POS, r: 150, n: 3 }, physl(1, 2.0)]);
        fx.check_clean("3096 lv1");
    }

    /// No time bomb in the bag: -12.
    #[test]
    fn delay_trap_try_cast_needs_bomb() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3096, pc, mob, 1).0, -12);
    }

    /// The f32 reciprocal multiply differs from a division (lv 2, 7 targets).
    #[test]
    fn delay_trap_factor_is_reciprocal_multiply() {
        let k = (1.0f32 + 1.0f32 * 2.0) * (1f32 / 7.0);
        assert_eq!(k, 0.42857146);
        assert_ne!(k, 3.0f32 / 7.0);
    }
}
