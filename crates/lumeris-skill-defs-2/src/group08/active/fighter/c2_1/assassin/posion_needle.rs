//! Assassin skill PosionNeedle: a poisoned needle that may poison and weaken the target.
//! Registered ids: 2140.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, set_flag, take_one, weapon_element};

const ATK1: [var_stat::Field; 3] = [|s| &mut s.min_atk1_skill, |s| &mut s.min_atk2_skill, |s| &mut s.min_atk3_skill];
const ATK2: [var_stat::Field; 3] = [|s| &mut s.max_atk1_skill, |s| &mut s.max_atk2_skill, |s| &mut s.max_atk3_skill];
const MATK: var_stat::Field = |s| &mut s.min_matk_skill;
const MATK2: var_stat::Field = |s| &mut s.max_matk_skill;

/// Takes one needle 10038102, else -57.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if take_one(w, s, 10038102) { 0 } else { -57 }
}

/// `can_addition_apply("PosionNeedle", 25+5*lv)` → the "PosionNeedle" buff (3000 ms) on d, then one physical
/// attack at 1.0. RNG: one `can_addition_apply` draw in `0..=99` → [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if can_addition_apply(w, s, d, "PosionNeedle", 25 + 5 * i32::from(lv)) {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "PosionNeedle", 3000, 3000, beh));
    }
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, 1f32);
}

const KEYS: [(&str, &[var_stat::Field]); 4] = [
    ("PosionNeedle_ATK1", &ATK1),
    ("PosionNeedle_ATK2", &ATK2),
    ("PosionNeedle_MATK", &[MATK]),
    ("PosionNeedle_MATK2", &[MATK2]),
];

/// Poison icon, BUFF_CHANGE, then `_skill` cuts of min_atk_bs/2, max_atk_bs/2 and max_matk_bs/2 (intentional: the
/// max_matk_bs value is used for both MATK keys).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Poison, true);
    bc(w, a);
    let Some(st) = w.resolve(a).map(|x| x.actor.status.clone()) else { return };
    let (mn, mx, m) = (i32::from(st.min_atk_bs) / 2, i32::from(st.max_atk_bs) / 2, i32::from(st.max_matk_bs) / 2);
    for ((key, fields), v) in KEYS.into_iter().zip([mn, mx, m, m]) {
        c.set_var(key, v);
        add_i16(w, a, fields, -v);
    }
}

/// Clears the icon, BUFF_CHANGE, gives the cuts back.
// intentional: clears the Poison icon even while a real Poison runs; the client shows no icon then
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Poison, false);
    bc(w, a);
    for (key, fields) in KEYS {
        add_i16(w, a, fields, c.var(key));
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// Roll 0 lands the needle before the hit; mob atk_bs 100 → min_atk*_skill -0, max_atk*_skill -50.
    #[tokio::test(start_paused = true)]
    async fn posion_needle_trace() {
        let mut fx = SkillFixture::new();
        let mut s = vec![0];
        s.extend(PHYS);
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(mob).expect("mob").status.max_atk_bs = 100;
        proc_only(&mut fx, 2140, pc, mob, 1);
        assert_eq!(fx.rng_args()[0], (0, 99));
        let t = fx.trace();
        assert_eq!(t[0], Tr::Apply { name: "PosionNeedle".into(), target: mob, life: 3000 });
        assert!(matches!(t[1], Tr::Phys { n: 1, .. }));
        assert_eq!(st(&fx, mob).max_atk3_skill, -50);
        assert!(flag(&fx, mob, BuffFlag::Poison));
        fx.t.advance(3001).await;
        assert_eq!(st(&fx, mob).max_atk3_skill, 0);
        assert!(!flag(&fx, mob, BuffFlag::Poison));
    }

    #[test]
    fn posion_needle_try_cast_no_item() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2140, pc, mob, 1).0, -57);
    }
}
