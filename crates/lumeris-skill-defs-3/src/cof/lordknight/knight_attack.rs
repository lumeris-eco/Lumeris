//! Knight Attack: the Lord Knight breaks parries, lowers defence and sometimes heals itself.
//! Registered ids: 20010.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_map_core::combat::damage::{AttackResult, fix_attack_1, physical_attack_2};
use lumeris_map_core::combat::skill_util::show_vessel;
use lumeris_skill::kit::area::targets;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// Valid targets within 100 of `d` (`d` itself included); one with `Parry` rolls the break roll and
/// on success loses `Parry` (detached, its timer still ends it) and gets a "KnightAttack" buff for 5000 ms (def
/// down); the heal roll `< 8` heals the caster by `max_hp * 0.005 * count` (as i32) via `show_vessel` and a holy
/// fixed attack of `-hpadd` on itself; then a neutral physical attack (x1.0) on all of them.
/// RNG: break roll `next(0, 10) < 5` per valid target with `Parry`, in area order; heal roll `next(0, 100) < 8`;
/// then the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut real = Vec::new();
    for act in targets(w, s, d, 100, true) {
        real.push(act);
        // break roll (only when `Parry` is present)
        if additions::has(w, act, "Parry") && w.rnd(0, 10) < 5 {
            additions::detach(w, act, "Parry");
            let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
            additions::apply(w, act, default_buff(arg.skill.clone(), "KnightAttack", 5000, 5000, beh));
        }
    }
    // heal roll
    if w.rnd(0, 100) < 8 {
        let hp_rate = 0.005f32 * real.len() as f32;
        let max_hp = w.resolve(s).map_or(0, |a| a.actor.max_hp);
        let hpadd = cast_i32_f32(max_hp as f32 * hp_rate);
        show_vessel(w, s, hpadd.wrapping_neg(), 0, 0, AttackResult::Hit);
        let mut arg2 = arg.partial_clone();
        fix_attack_1(w, s, s, &mut arg2, Element::Holy, hpadd.wrapping_neg() as f32);
    }
    physical_attack_2(w, s, &real, arg, Element::Neutral, 1.0);
}

/// Stores `def` in "KnightAttackDownDef" and lowers `def_add_skill` by it (as i16).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    let value = i32::from(x.status.def);
    c.set_var("KnightAttackDownDef", value);
    x.status.def_add_skill = x.status.def_add_skill.wrapping_sub(cast_i16(value));
}

/// Gives back the stored "KnightAttackDownDef" to `def_add_skill`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.def_add_skill = x.status.def_add_skill.wrapping_add(cast_i16(c.var("KnightAttackDownDef")));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::default_buff as plain_buff;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::cof::discard::cloud_palm::tests::PA;
    use crate::sunflower::passive_str::tests::{run, tr};

    fn valid(fx: &mut SkillFixture) -> usize {
        let (mob, pc) = (fx.mob, fx.pc);
        let n = targets(&mut fx.t.w, mob, pc, 100, true).len();
        fx.trace();
        n
    }

    /// No `Parry`: no break roll; heal roll = 8 (no heal); physical attack over the valid targets around `d`.
    #[test]
    fn knight_attack_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let n = valid(&mut fx);
        fx.script([8].into_iter().chain(PA.repeat(n)));
        run(&mut fx, 20010, mob, pc, 1);
        assert_eq!(tr(&mut fx), [Tr::Phys { n, element: Element::Neutral as u8, atk_bonus: 1.0, def_type: 0, overload: 2 }]);
        assert_eq!(fx.rng_args()[0], (0, 100));
        fx.check_clean("20010");
    }

    /// Parrying PC, break roll = 4: `Parry` detached, "KnightAttack" (def down) applied; heal roll = 7: the boss heals
    /// itself by `1000 * 0.005 * n` (as i32) via a holy fixed attack of `-hpadd`.
    #[test]
    fn knight_attack_parry_and_heal() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| additions::apply(w, pc, plain_buff(None, "Parry", 60_000)));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.def = 40;
        }
        let n = valid(&mut fx);
        fx.script([4, 7].into_iter().chain(PA.repeat(n)));
        run(&mut fx, 20010, mob, pc, 1);
        let hpadd = cast_i32_f32(1000.0f32 * (0.005f32 * n as f32));
        let t = tr(&mut fx);
        assert!(t.contains(&Tr::Apply { name: "KnightAttack".into(), target: pc, life: 5000 }));
        assert!(t.contains(&Tr::Fix { dmg: -hpadd }));
        assert_eq!(fx.rng_args()[..2], [(0, 10), (0, 100)]);
        assert!(!additions::has(&fx.t.w, pc, "Parry"), "detached");
        assert!(additions::variable(&fx.t.w, pc, "KnightAttack", "KnightAttackDownDef").is_some());
    }

    /// Two valid `Parry` targets A, B; break rolls = [3, 7], heal roll = 5; caster max HP 100000. A: `Parry`
    /// detached, "KnightAttack" (def 200 → stored 200, `def_add_skill -= 200`); B unchanged;
    /// hpadd = 100000 * 0.005 * 2 (as i32) = 1000.
    #[test]
    fn knight_attack_rng() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let order = targets(&mut fx.t.w, mob, pc, 100, true);
        assert_eq!(order.len(), 2, "PC and partner around d");
        let (a, b) = (order[0], order[1]);
        for k in [a, b] {
            fx.t.step(|w| additions::apply(w, k, plain_buff(None, "Parry", 60_000)));
            if let Ok(x) = fx.t.w.actor_mut(k) {
                (x.status.def, x.status.def_add_skill) = (200, 0);
            }
        }
        if let Ok(x) = fx.t.w.actor_mut(mob) {
            x.max_hp = 100_000;
        }
        fx.trace();
        fx.script([3, 7, 5].into_iter().chain(PA.repeat(2)));
        run(&mut fx, 20010, mob, pc, 1);
        let t = tr(&mut fx);
        assert_eq!(fx.rng_args()[..3], [(0, 10), (0, 10), (0, 100)]);
        assert!(t.contains(&Tr::Apply { name: "KnightAttack".into(), target: a, life: 5000 }));
        assert!(!t.contains(&Tr::Apply { name: "KnightAttack".into(), target: b, life: 5000 }));
        assert!(t.contains(&Tr::Fix { dmg: -1000 }));
        assert_eq!(additions::variable(&fx.t.w, a, "KnightAttack", "KnightAttackDownDef"), Some(200));
        assert_eq!(fx.t.w.actor(a).map(|x| x.status.def_add_skill), Ok(-200));
        assert!(!additions::has(&fx.t.w, a, "Parry"));
        assert!(additions::has(&fx.t.w, b, "Parry"));
        assert_eq!(fx.t.w.actor(b).map(|x| x.status.def_add_skill), Ok(0));
    }
}
