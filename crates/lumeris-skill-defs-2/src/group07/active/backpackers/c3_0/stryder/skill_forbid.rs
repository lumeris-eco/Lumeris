//! Stryder skill Skill Forbid: may stop the target from using skills for a while.
//! Registered ids: 3385.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, flag_bc};
use crate::group07::active::backpackers::c3_0::harvest::plant_field::local_rnd;
use crate::group07::active::backpackers::c3_0::harvest::twine::is_boss;

/// -1 on a boss target.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| is_boss(w, d)) { -1 } else { 0 }
}

/// Life by target type (PC or mob table; 2000 ms for a boss caster); fails when
/// `local_rnd(0,100) > {0,95,90,85,80,75}[lv]`; else buff "SkillForbid" on `d` (the cast code blocks casting).
/// RNG: one local draw `local_rnd(0, 100)` (upper bound exclusive), no world RNG draw.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut lifetime = [0, 3000, 4000, 4000, 4000, 5000];
    if w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Mob) {
        lifetime = [0, 15000, 18000, 21000, 24000, 30000];
    }
    if is_boss(w, s) {
        lifetime = [0, 2000, 2000, 2000, 2000, 2000];
    }
    // the local draw comes before the level lookup
    let r = local_rnd(0, 100);
    // intentional: a level past the table ends the skill here
    let (Some(&rate), Some(&life)) = ([0, 95, 90, 85, 80, 75].get(usize::from(lv)), lifetime.get(usize::from(lv))) else { return };
    if r > rate {
        return;
    }
    additions::apply(w, d, buff(arg, "SkillForbid", life, start, end));
}

/// Sets SkillSilence3RD and broadcasts the buff change.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::SkillSilence3RD, true, true);
}

/// Clears SkillSilence3RD and broadcasts the buff change.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::SkillSilence3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{run, tc};
    use crate::group07::active::backpackers::c3_0::harvest::plant_field::LOCAL;

    /// lv 1 on the mob: local 95 passes (`> 95` fails), SkillForbid 15 s, no world RNG draw.
    #[tokio::test(start_paused = true)]
    async fn skill_forbid_lv1_on_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3385, 1, pc, mob), 0);
        LOCAL.with(|q| q.borrow_mut().push_back(95));
        run(&mut fx, 3385, 1, pc, mob);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "SkillForbid".into(), target: mob, life: 15000 }]);
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.buff.test(BuffFlag::SkillSilence3RD)));
        fx.t.advance(15_001).await;
        assert!(fx.t.w.actor(mob).is_ok_and(|a| !a.buff.test(BuffFlag::SkillSilence3RD)));
        fx.check_clean("3385 lv1");
    }

    /// lv 1 on a PC (mob caster): local 96 fails.
    #[test]
    fn skill_forbid_lv1_roll_fails() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        LOCAL.with(|q| q.borrow_mut().push_back(96));
        run(&mut fx, 3385, 1, mob, pc);
        assert!(fx.trace().is_empty());
    }
}
