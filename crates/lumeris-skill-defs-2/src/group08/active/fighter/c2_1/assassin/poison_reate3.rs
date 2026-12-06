//! Assassin skill PoisonReate3: an attack buff that may poison the holder.
//! Registered ids: 2047.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::poison};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, job_skill, pm_lv, set_flag, take_one};

const RATE: [i32; 6] = [0, 0, 12, 24, 36, 50];
const MAX: [(&str, var_stat::Field); 3] = [
    ("PoisonReate1_Max", |s| &mut s.max_atk1_skill),
    ("PoisonReate2_Max", |s| &mut s.max_atk2_skill),
    ("PoisonReate3_Max", |s| &mut s.max_atk3_skill),
];
const MIN: [(&str, var_stat::Field); 3] = [
    ("PoisonReate1_Min", |s| &mut s.min_atk1_skill),
    ("PoisonReate2_Min", |s| &mut s.min_atk2_skill),
    ("PoisonReate3_Min", |s| &mut s.min_atk3_skill),
];

/// Takes one 10000353, else -2.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if take_one(w, s, 10000353) { 0 } else { -2 }
}

/// PC only: puts the "PoisonReate3" buff on s for `(300000-30000*lv) [* (1.5+0.5*pm) as i32]` ms, where `pm` is the
/// poison mastery level (994). RNG: none (the start handler rolls).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let mut life = 300000 - 30000 * i32::from(lv);
    if job_skill(w, s, 994).is_some() {
        life *= cast_i32_f32(1.5f32 + 0.5f32 * f32::from(pm_lv(w, s)));
    }
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "PoisonReate3", life, life, beh));
}

/// atk up by `k*atk_bs`, then a self roll `can_addition_apply_default(Poison, rate)` → `poison(7000)`.
/// RNG: one `can_addition_apply_default` draw in `0..=99`.
// Level 6 is past the rate table: the buff runs but adds nothing.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = lv(c);
    let Some(&base) = RATE.get(usize::from(l)) else { return };
    let pm = pm_lv(w, a);
    let rate = if job_skill(w, a, 994).is_some() { (base - 10 * i32::from(pm)).max(0) } else { base };
    let k = 0.05f32 + 0.02f32 * f32::from(l) + 0.02f32 * f32::from(pm);
    let Some((mx, mn)) = w.resolve(a).map(|x| {
        let st = &x.actor.status;
        (cast_i32_f32(k * f32::from(st.max_atk_bs)), cast_i32_f32(k * f32::from(st.min_atk_bs)))
    }) else {
        return;
    };
    let list: Vec<(&str, var_stat::Field, i32)> =
        MAX.iter().map(|&(n, f)| (n, f, mx)).chain(MIN.iter().map(|&(n, f)| (n, f, mn))).collect();
    var_stat::start(w, a, c, &list);
    if can_addition_apply_default(w, a, a, DefaultAdditions::Poison, rate) {
        let b = poison(w, c.skill.clone(), a, 7000);
        additions::apply(w, a, b);
    }
    set_flag(w, a, BuffFlag::MinAtkUp, true);
    set_flag(w, a, BuffFlag::MaxAtkUp, true);
    bc(w, a);
}

/// Takes the atk bonuses back, flags off, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &MAX);
    var_stat::end(w, a, c, &MIN);
    set_flag(w, a, BuffFlag::MinAtkUp, false);
    set_flag(w, a, BuffFlag::MaxAtkUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 2, atk_bs 100/50: k 0.09 → max +9, min +4; poison roll 11 < 12 lands (7000 ms).
    #[tokio::test(start_paused = true)]
    async fn poison_reate3_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([11]);
        let pc = fx.pc;
        {
            let st = &mut fx.t.w.actor_mut(pc).expect("pc").status;
            (st.max_atk_bs, st.min_atk_bs) = (100, 50);
        }
        proc_only(&mut fx, 2047, pc, pc, 2);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        let t = fx.trace();
        assert_eq!(t[0], Tr::Apply { name: "PoisonReate3".into(), target: pc, life: 240_000 });
        assert!(t.contains(&Tr::Apply { name: "Poison".into(), target: pc, life: 7000 }));
        // Poison halves the base atk on top: 9 - 50, 4 - 25; it ends on its 2000 ms tick after 7000
        assert_eq!((st(&fx, pc).max_atk2_skill, st(&fx, pc).min_atk3_skill), (-41, -21));
        fx.t.advance(8001).await;
        assert_eq!((st(&fx, pc).max_atk2_skill, st(&fx, pc).min_atk3_skill), (9, 4));
        fx.t.advance(240_001).await;
        assert_eq!((st(&fx, pc).max_atk2_skill, st(&fx, pc).min_atk3_skill), (0, 0));
    }

    #[test]
    fn poison_reate3_try_cast_no_item() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2047, pc, pc, 1).0, -2);
    }
}
