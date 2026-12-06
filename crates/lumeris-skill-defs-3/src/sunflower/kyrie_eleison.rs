//! KyrieEleison: mob skill that buffs its target once per wounded ally nearby.
//! Registered ids: 27053.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area::area;
use lumeris_skill::kit::common::bc;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::high_heal::lower_ratio;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each actor within 500 of s with a lower integer HP ratio than s that is not attackable, a 120000 ms
/// `default_buff` "MobKyrie" on **d**. RNG: none.
// intentional: the buff goes to d (not the wounded actor), once per match, each replacing the previous; the ratio is
// always compared against s
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in area(w, s, 500, false) {
        if lower_ratio(w, act, s) && !check_valid_attack_target(w, s, act) {
            let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
            additions::apply(w, d, default_buff(arg.skill.clone(), "MobKyrie", 120_000, 120_000, beh));
        }
    }
}

/// Stores `MobKyrie = 10` and broadcasts the buff state.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("MobKyrie", 10);
    bc(w, a);
}

/// Does nothing.
fn end(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{mob_at, run, tr};

    /// Mob caster on the PC: two wounded allied mobs → MobKyrie applied twice on d (the PC), var 10.
    #[test]
    fn kyrie_eleison_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        for x in [10250, 10350] {
            let k = mob_at(&mut fx, x, 10050);
            if let Ok(a) = fx.t.w.actor_mut(k) {
                a.hp = 10;
            }
        }
        run(&mut fx, 27053, mob, pc, 1);
        let apply = Tr::Apply { name: "MobKyrie".into(), target: pc, life: 120_000 };
        assert_eq!(tr(&mut fx), [apply.clone(), apply]);
        assert_eq!(additions::variable(&fx.t.w, pc, "MobKyrie", "MobKyrie"), Some(10));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("27053");
    }

    /// Nobody wounded: nothing applied.
    #[test]
    fn kyrie_eleison_nobody_wounded() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 27053, mob, pc, 1);
        assert!(tr(&mut fx).is_empty());
    }
}
