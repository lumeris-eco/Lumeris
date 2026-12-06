//! Str Vit Agi Down One (Sorcerer): a chance to weaken one target's stats.
//! Registered ids: 3255.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_skill::kit::common::{bc_to, set_flag};
use lumeris_skill::kit::{default_buff, var_stat::Field};
use lumeris_skill::prelude::*;

const LIFE: [i32; 6] = [0, 15000, 20000, 25000, 27000, 30000];
const STR: [i32; 6] = [0, 5, 6, 7, 8, 10];
const AGI: [i32; 6] = [0, 9, 12, 14, 16, 18];
const VIT: [i32; 6] = [0, 6, 7, 8, 11, 12];

const PC_FIELDS: [(&str, Field); 3] = [
    ("StrVitAgiDownOne_str", |s| &mut s.str_skill),
    ("StrVitAgiDownOne_agi", |s| &mut s.agi_skill),
    ("StrVitAgiDownOne_vit", |s| &mut s.vit_skill),
];
const MOB_FIELDS: [(&str, Field); 8] = [
    ("StrVitAgiDownOne_minatk1", |s| &mut s.min_atk1_skill),
    ("StrVitAgiDownOne_minatk2", |s| &mut s.min_atk2_skill),
    ("StrVitAgiDownOne_minatk3", |s| &mut s.min_atk3_skill),
    ("StrVitAgiDownOne_maxatk1", |s| &mut s.max_atk1_skill),
    ("StrVitAgiDownOne_maxatk2", |s| &mut s.max_atk2_skill),
    ("StrVitAgiDownOne_maxatk3", |s| &mut s.max_atk3_skill),
    ("StrVitAgiDownOne_savoid", |s| &mut s.avoid_melee_skill),
    ("StrVitAgiDownOne_def", |s| &mut s.def_skill),
];
const PC_FLAGS: [BuffFlag; 3] = [BuffFlag::STRDown, BuffFlag::AGIDown, BuffFlag::DefDown];
const MOB_FLAGS: [BuffFlag; 4] = [BuffFlag::MinAtkDown, BuffFlag::MaxAtkDown, BuffFlag::ShortDodgeDown, BuffFlag::DefRateDown];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `rnd(0, 99) < 10 + 10 * lv` → the "StrVitAgiDownOne" buff on `d` for `LIFE[lv]` ms. RNG: one draw `next(0, 99)`.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 10 + 10 * i32::from(lv);
    // intentional: a level past the table ends the skill here, before the draw
    let Some(&life) = LIFE.get(usize::from(lv)) else { return };
    // the chance draw
    if w.rnd(0, 99) < rate {
        let b = default_buff(arg.skill.clone(), "StrVitAgiDownOne", life, life, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
        additions::apply(w, d, b);
    }
}

fn level(c: &AdditionCore) -> usize {
    usize::from(c.skill.as_ref().map_or(0, |k| k.level))
}

/// For each field: stores `v` under its key and lowers the status field by `v` (as i16).
fn down(w: &mut World, a: ActorKey, c: &mut AdditionCore, list: &[(&str, Field)], vals: &[i32]) {
    let Ok(actor) = w.actor_mut(a) else { return };
    for (&(key, f), &v) in list.iter().zip(vals) {
        c.set_var(key, v);
        let x = f(&mut actor.status);
        *x = x.wrapping_sub(cast_i16(v));
    }
}

/// A PC loses STR/AGI/VIT by level; a mob-kind actor (mob, pet, shadow, golem) loses `base * (0.1 + 0.04 * lv)`
/// (as i32) of min/max atk 1-3 and melee avoid, and `10 + 4 * lv` def; sets the flags; BUFF_CHANGE (to the PC
/// itself only).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = level(c);
    let Some(actor) = w.resolve(a).map(|x| &x.actor) else { return };
    let is_pc = actor.as_pc().is_some();
    if is_pc {
        let v = [STR, AGI, VIT].map(|t| t.get(lv).copied().unwrap_or(0));
        down(w, a, c, &PC_FIELDS, &v);
        PC_FLAGS.iter().for_each(|&f| set_flag(w, a, f, true));
    } else if actor.as_mob().is_some() {
        let st = &actor.status;
        let k = 0.1f32 + 0.04f32 * f32::from(c.skill.as_ref().map_or(0, |k| k.level));
        let p = |b: u16| cast_i32_f32(f32::from(b) * k);
        let def = 10 + 4 * i32::from(c.skill.as_ref().map_or(0, |k| k.level));
        let v = [p(st.min_atk1), p(st.min_atk2), p(st.min_atk3), p(st.max_atk1), p(st.max_atk2), p(st.max_atk3), p(st.avoid_melee), def];
        down(w, a, c, &MOB_FIELDS, &v);
        MOB_FLAGS.iter().for_each(|&f| set_flag(w, a, f, true));
    }
    bc_to(w, a, is_pc);
}

/// Adds the stored values back, clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Some(actor) = w.resolve(a).map(|x| &x.actor) else { return };
    let is_pc = actor.as_pc().is_some();
    let (list, flags): (&[(&str, Field)], &[BuffFlag]) = if is_pc {
        (&PC_FIELDS, &PC_FLAGS)
    } else if actor.as_mob().is_some() {
        (&MOB_FIELDS, &MOB_FLAGS)
    } else {
        (&[], &[])
    };
    if let Ok(actor) = w.actor_mut(a) {
        for &(key, f) in list {
            let x = f(&mut actor.status);
            *x = x.wrapping_add(cast_i16(c.var(key)));
        }
    }
    flags.iter().for_each(|&f| set_flag(w, a, f, false));
    bc_to(w, a, is_pc);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 2 on the mob (min_atk1 100, def 0): draw 29 < 30 → 20000 ms; min_atk1 -18 (factor 0.18), def -18.
    #[tokio::test(start_paused = true)]
    async fn str_vit_agi_down_one_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script([29]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.min_atk1 = 100;
        }
        assert_eq!(cast(&mut fx, 3255, pc, mob, 2).0, 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert!(fx.trace().contains(&apply("StrVitAgiDownOne", mob, 20000)));
        let st = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.min_atk1_skill, a.status.def_skill)).unwrap_or_default();
        assert_eq!(st(&fx), (-18, -18));
        assert!(flag(&fx, mob, BuffFlag::DefRateDown));
        fx.t.advance(20_001).await;
        assert_eq!(st(&fx), (0, 0));
        fx.check_clean("3255");
    }

    /// The PC branch: STR/AGI/VIT -5/-9/-6 at lv 1; a draw of 20 misses (rate 20).
    #[test]
    fn str_vit_agi_down_one_pc_branch_and_miss() {
        let mut fx = SkillFixture::new();
        fx.script([19, 20]);
        let (pc, mob) = (fx.mob, fx.pc);
        proc_only(&mut fx, 3255, pc, mob, 1);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.str_skill).ok(), Some(-5));
        assert!(flag(&fx, mob, BuffFlag::AGIDown));
        additions::remove(&mut fx.t.w, mob, "StrVitAgiDownOne");
        proc_only(&mut fx, 3255, pc, mob, 1);
        assert!(!additions::has(&fx.t.w, mob, "StrVitAgiDownOne"));
    }

    /// Level 6 is past the lifetime table: the skill ends before the draw.
    #[test]
    fn str_vit_agi_down_one_level_6_no_draw() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3255, pc, mob, 6);
        assert!(fx.rng_args().is_empty());
    }
}
