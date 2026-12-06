//! Assassin skill PosionReate2: a defence buff that may poison the holder.
//! Registered ids: 2046.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::poison};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, job_skill, pm_lv, set_flag, take_one};

/// Takes one 10000353, else -2.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if take_one(w, s, 10000353) { 0 } else { -2 }
}

/// PC caster only: puts the "PoisonReate2" buff on `d` for `150000 [+ 150000 * (1.5+0.5*pm) as i32]` ms, where
/// `pm` is the poison mastery level (994). RNG: none (the start handler rolls).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let mut life = 150000;
    if job_skill(w, s, 994).is_some() {
        life += life * cast_i32_f32(1.5f32 + 0.5f32 * f32::from(pm_lv(w, s)));
    }
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "PoisonReate2", life, life, beh));
}

/// def up, then a self roll `can_addition_apply_default(Poison, rate)` → `poison(7000)`.
/// RNG: one `can_addition_apply_default` draw in `0..=99`.
// intentional: `l_down` uses the main 994 level only, while the rate uses the higher of dual and main
// A non-PC holder counts as not knowing 994.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let mut rate = 50;
    let mut main = 0u8;
    if let Some((dual, m)) = job_skill(w, a, 994) {
        main = m;
        rate = (rate - 10 * i32::from(dual.max(m))).max(0);
    }
    let l = lv(c);
    let l_down = 0.01f32 + 0.03f32 * f32::from(l) + 0.01f32 * f32::from(main);
    let r_down = 8 + 2 * i32::from(l);
    let Ok(x) = w.actor_mut(a) else { return };
    let def_add = cast_i32_f32(f32::from(x.status.def) * l_down);
    x.status.def_skill = x.status.def_skill.wrapping_add(cast_i16(def_add));
    x.status.def_add_skill = x.status.def_add_skill.wrapping_add(cast_i16(r_down));
    c.set_var("PosionReate2_def", def_add);
    c.set_var("PosionReate2_def_add", r_down);
    set_flag(w, a, BuffFlag::DefUp, true);
    set_flag(w, a, BuffFlag::DefRateUp, true);
    if can_addition_apply_default(w, a, a, DefaultAdditions::Poison, rate) {
        let b = poison(w, c.skill.clone(), a, 7000);
        additions::apply(w, a, b);
    }
    bc(w, a);
}

/// Takes the def bonuses back, flags off, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.def_skill = x.status.def_skill.wrapping_sub(cast_i16(c.var("PosionReate2_def")));
        x.status.def_add_skill = x.status.def_add_skill.wrapping_sub(cast_i16(c.var("PosionReate2_def_add")));
    }
    set_flag(w, a, BuffFlag::DefUp, false);
    set_flag(w, a, BuffFlag::DefRateUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 1, def 100: def_skill +4 (0.04), def_add_skill +10; poison roll 50 misses (rate 50).
    #[tokio::test(start_paused = true)]
    async fn posion_reate2_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([50]);
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").status.def = 100;
        proc_only(&mut fx, 2046, pc, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PoisonReate2".into(), target: pc, life: 150_000 }]);
        assert_eq!((st(&fx, pc).def_skill, st(&fx, pc).def_add_skill), (4, 10));
        fx.t.advance(150_001).await;
        assert_eq!((st(&fx, pc).def_skill, st(&fx, pc).def_add_skill), (0, 0));
    }

    /// `l_down` reads the main 994 level only: 994 lv 5 known only as a dual-job skill zeroes the poison rate but
    /// leaves `l_down` at 0.04 (def 100: +4); the life still uses the dual level.
    #[test]
    fn posion_reate2_dual_level_ignored_by_ldown() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").status.def = 100;
        fx.t.w.pc_mut(pc).expect("pc").dual_job_skills.push(crate::group09::active::fighter::c2_2::bountyhunter::slash::t::sk(994, 5));
        proc_only(&mut fx, 2046, pc, pc, 1);
        // rate 0: `can_addition_apply_default` makes no draw
        assert!(fx.rng_args().is_empty());
        let names: Vec<_> = fx.trace().into_iter().filter_map(|t| if let Tr::Apply { name, life, .. } = t { Some((name, life)) } else { None }).collect();
        assert_eq!(names, [("PoisonReate2".to_string(), 150_000 + 150_000 * 4)]);
        assert_eq!(st(&fx, pc).def_skill, 4);
    }

    #[test]
    fn posion_reate2_mob_caster_noop() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        proc_only(&mut fx, 2046, mob, mob, 1);
        assert!(fx.trace().is_empty());
    }

    #[test]
    fn posion_reate2_try_cast_no_item() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2046, pc, pc, 1).0, -2);
    }
}
