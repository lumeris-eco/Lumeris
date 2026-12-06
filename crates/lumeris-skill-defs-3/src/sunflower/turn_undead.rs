//! TurnUndead: holy strike on undead targets: 30% to deal their full HP, else weak holy magic.
//! Registered ids: 27059.

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::damage::{fix_attack_1, magic_attack_1};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::prelude::*;

/// The undead gate of `try_cast` and `proc`: a mob needs `status.undead`, a PC the `Undead` buff flag, anything else
/// passes.
fn undead(w: &World, d: ActorKey) -> bool {
    match w.resolve(d).map(|a| &a.actor) {
        Some(Actor::Mob(m)) => m.status.undead,
        Some(a @ Actor::Pc(_)) => a.buff.test(BuffFlag::Undead),
        _ => true,
    }
}

/// 0 for an undead target, else -14.
// security: a cast without a target is refused
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| undead(w, d)) { 0 } else { -14 }
}

/// Undead gate; valid d → roll `rnd(1, 100) <= 30` → `fix_attack_1(d, Holy, d.hp)`, else
/// `magic_attack_1(d, Holy, 0.01)`. RNG: the roll, then the attack's draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if !undead(w, d) || !check_valid_attack_target(w, s, d) {
        return;
    }
    // 30% to deal the target's current HP
    if w.rnd(1, 100) <= 30 {
        let hp = w.resolve(d).map_or(0, |a| a.actor.hp);
        fix_attack_1(w, s, d, arg, Element::Holy, hp as f32);
    } else {
        magic_attack_1(w, s, d, arg, Element::Holy, 0.01);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::holy_light::tests::MAG;
    use crate::sunflower::passive_str::tests::{run, tr, try_};

    fn set_undead(fx: &mut SkillFixture, k: ActorKey) {
        if let Ok(Actor::Mob(m)) = fx.t.w.actor_mut(k) {
            m.status.undead = true;
        }
        if let Ok(a) = fx.t.w.actor_mut(k) {
            a.buff.set(BuffFlag::Undead, true);
        }
    }

    #[test]
    fn turn_undead_try_cast_needs_undead() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        assert_eq!(try_(&mut fx, 27059, pc, Some(mob)), -14);
        assert_eq!(try_(&mut fx, 27059, mob, Some(pc)), -14);
        assert_eq!(try_(&mut fx, 27059, pc, None), -14);
        assert_eq!(try_(&mut fx, 27059, pc, Some(partner)), 0);
        set_undead(&mut fx, mob);
        set_undead(&mut fx, pc);
        assert_eq!(try_(&mut fx, 27059, pc, Some(mob)), 0);
        assert_eq!(try_(&mut fx, 27059, mob, Some(pc)), 0);
    }

    /// Undead mob HP 777: roll = 30 → holy fixed attack 777.
    #[test]
    fn turn_undead_holy_fix() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        set_undead(&mut fx, mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.hp = 777;
        }
        fx.script([30, 6000]);
        run(&mut fx, 27059, pc, mob, 1);
        assert_eq!(tr(&mut fx).first(), Some(&Tr::Fix { dmg: 777 }));
        assert_eq!(fx.rng_args()[0], (1, 100));
    }

    /// Undead mob, roll = 30 → fixed attack for the mob's HP (1000); roll = 31 → magic attack x0.01.
    #[test]
    fn turn_undead_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        set_undead(&mut fx, mob);
        fx.script([30, 6000]);
        run(&mut fx, 27059, pc, mob, 1);
        assert_eq!(tr(&mut fx), [Tr::Fix { dmg: 1000 }, Tr::Magic { n: 1, element: Element::Holy as u8, k: 1000.0 }]);
        assert_eq!(fx.rng_args(), [(1, 100), (0, 6000)], "R1, WeaponWorn (a fixed attack draws no matk)");
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        set_undead(&mut fx, mob);
        fx.script([31].into_iter().chain(MAG));
        run(&mut fx, 27059, pc, mob, 1);
        assert_eq!(tr(&mut fx), [Tr::Magic { n: 1, element: Element::Holy as u8, k: 0.01 }]);
        assert_eq!(fx.rng_args(), [(1, 100), (0, 0), (0, 6000)]);
        fx.check_clean("27059");
    }

    /// Not undead: no draw, no attack.
    #[test]
    fn turn_undead_living_target_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 27059, pc, mob, 1);
        assert!(tr(&mut fx).is_empty());
    }
}
