//! Monster skill Poison: may poison the target, then a physical hit.
//! Registered ids: 7500.
//!
//! Also holds the status-roll helpers the other monster skills of this group share.

use lumeris_db::global::AttackType;
use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::{self, Buff, concrete::poison};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

/// Builds an addition from the skill, the target and the lifetime in ms.
pub(crate) type Make = fn(&mut World, Option<Skill>, ActorKey, i32) -> Buff;

/// Applies `make(skill, t, life)` to `t` when `can_addition_apply_default` passes the `kind` roll at `rate` percent.
/// RNG: the roll.
#[allow(clippy::too_many_arguments)]
pub(crate) fn roll(w: &mut World, s: ActorKey, t: ActorKey, arg: &SkillArg, kind: DefaultAdditions, rate: i32, make: Make, life: i32) {
    if can_addition_apply_default(w, s, t, kind, rate) {
        let b = make(w, arg.skill.clone(), t, life);
        additions::apply(w, t, b);
    }
}

/// Status strike, roll first: attack type BLOW; `roll` → addition on `d`; one Neutral `physical_attack_1`, factor `f`.
/// RNG: the roll, then the physical attack draws.
#[allow(clippy::too_many_arguments)]
pub(crate) fn strike(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, kind: DefaultAdditions, rate: i32, make: Make, life: i32, f: f32) {
    arg.attack_type = AttackType::Blow as u8;
    roll(w, s, d, arg, kind, rate, make, life);
    physical_attack_1(w, s, d, arg, Element::Neutral, f);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; a 50% `Poison` roll on `d` applies `poison` for 5000 ms; then one Neutral `physical_attack_1`, factor 0.8.
/// RNG: the status roll, then the `physical_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    strike(w, s, d, arg, DefaultAdditions::Poison, 50, poison, 5000, 0.8);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{run, try_};

    /// Engine draws of one physical attack mob → PC on the fixture: crit 50, hit 1, avoid 1 → Avoid (no damage draws,
    /// whatever the recalculated stats).
    pub(crate) const PA: [i32; 3] = [50, 1, 1];

    /// Every monster skill of this group returns 0 from `try_cast` (a PC that has one bound casts it with no check), no
    /// draw.
    #[test]
    fn monster_try_cast_is_zero() {
        let ids = [6444, 20151, 20155, 25200].into_iter().chain(7500..=7542);
        for id in ids {
            let mut fx = SkillFixture::new();
            fx.script([]);
            let (pc, mob) = (fx.pc, fx.mob);
            assert_eq!(try_(&mut fx, id, pc, Some(mob), 1), 0, "{id}");
            assert!(fx.rng_args().is_empty());
        }
    }

    /// Mob casts `id` on the PC with `script`; returns (trace without Area/Remove noise, arg).
    pub(crate) fn mob_on_pc(id: u32, lv: u8, script: &[i32]) -> (SkillFixture, Vec<Tr>, SkillArg) {
        let mut fx = SkillFixture::new();
        fx.script(script.to_vec());
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = run(&mut fx, id, mob, pc, lv);
        let tr = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. } | Tr::Remove { .. })).collect();
        fx.check_clean(&id.to_string());
        (fx, tr, arg)
    }

    /// Makes `k` a boss mob (`check_mob_type(m, "boss")` holds).
    pub(crate) fn boss(fx: &mut SkillFixture, k: ActorKey) {
        if let Ok(a) = fx.t.w.actor_mut(k)
            && let Some(m) = a.as_mob_mut()
        {
            let d = lumeris_db::mob::MobData { mob_type: lumeris_db::mob::MobType::HUMAN_BOSS, ..Default::default() };
            m.base_data = Some(std::sync::Arc::new(d));
        }
    }

    /// Status strike, roll first: hit roll 0 → `name` on the PC, then the physical attack; miss roll 99 → the physical
    /// attack only.
    pub(crate) fn strike_case(id: u32, name: &str, life: i32, f: f32, roll_first: bool) {
        for (r, hit) in [(0, true), (99, false)] {
            let script: Vec<i32> = if roll_first { [r].into_iter().chain(PA).collect() } else { PA.into_iter().chain([r]).collect() };
            let (fx, tr, arg) = mob_on_pc(id, 1, &script);
            assert_eq!(arg.attack_type, AttackType::Blow as u8);
            let pc = fx.pc;
            let apply = Tr::Apply { name: name.into(), target: pc, life };
            let phys = tr.iter().position(|t| matches!(t, Tr::Phys { n: 1, element: 0, atk_bonus, .. } if *atk_bonus == f));
            let ap = tr.iter().position(|t| *t == apply);
            assert!(phys.is_some(), "{tr:?}");
            assert_eq!(ap.is_some(), hit, "{tr:?}");
            if let (Some(p), Some(a)) = (phys, ap) {
                assert_eq!(a < p, roll_first, "{tr:?}");
            }
            let draws: Vec<_> = fx.rng_args();
            let roll_at = if roll_first { 0 } else { draws.len() - 1 };
            assert_eq!(draws[roll_at], (0, 99));
        }
    }

    #[test]
    fn poison_perfume_trace() {
        strike_case(7500, "Poison", 5000, 0.8, true);
    }

    /// A boss target draws nothing and gets nothing; the physical attack still runs.
    #[test]
    fn poison_perfume_boss_no_roll() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        boss(&mut fx, mob);
        fx.script([6, 10, 40, 17, 0, 6000]);
        run(&mut fx, 7500, pc, mob, 1);
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Apply { .. })));
        assert!(!fx.rng_args().contains(&(0, 99)));
    }
}
