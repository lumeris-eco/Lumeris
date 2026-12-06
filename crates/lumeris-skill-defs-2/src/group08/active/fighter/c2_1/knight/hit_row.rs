//! Knight rapier strike that briefly lowers the target's minimum attack.
//! Registered ids: 2246.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, is_equipment_right};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::{lv, rh2};
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

const RATE: [f32; 7] = [0f32, 0.03, 0.06, 0.09, 0.12, 0.15, 0.9];
const FIELDS: [(&str, var_stat::Field); 3] = [
    ("HitRow_atk1_down", |s| &mut s.min_atk1_skill),
    ("HitRow_atk2_down", |s| &mut s.min_atk2_skill),
    ("HitRow_atk3_down", |s| &mut s.min_atk3_skill),
];

/// RAPIER or a RIGHT_HAND2 part, else -5; then a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if !(is_equipment_right(w, s, &[ItemType::RAPIER]) || rh2(w, s)) {
        return -5;
    }
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// One physical attack at 1.8, then the 1000 ms "HitRow" debuff on d (even on a miss).
/// RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, 1.8f32);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "HitRow", 1000, 1000, beh));
}

/// `min_atk{i}_skill -= min_atk{i} * RATE[lv]`, cast to i32.
// a level past the table (7 and up) lowers nothing
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Some(&r) = RATE.get(usize::from(lv(c))) else { return };
    let Some(v) = w.resolve(a).map(|x| {
        let st = &x.actor.status;
        [st.min_atk1, st.min_atk2, st.min_atk3].map(|m| cast_i32_f32(f32::from(m) * r))
    }) else {
        return;
    };
    let Ok(x) = w.actor_mut(a) else { return };
    for ((n, f), v) in FIELDS.into_iter().zip(v) {
        c.set_var(n, v);
        let p = f(&mut x.status);
        *p = p.wrapping_sub(cast_i16(v));
    }
}

/// Adds the stored values back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    for (n, f) in FIELDS {
        let p = f(&mut x.status);
        *p = p.wrapping_add(cast_i16(c.var(n)));
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 1: a physical attack at 1.8, then HitRow for 1000 ms lowers min_atk1_skill by 3% of min_atk1 100.
    #[tokio::test(start_paused = true)]
    async fn hit_row_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(mob).expect("mob").status.min_atk1 = 100;
        proc_only(&mut fx, 2246, pc, mob, 1);
        fx.rng_args();
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Phys { n: 1, atk_bonus, .. } if (atk_bonus - 1.8).abs() < 1e-6));
        assert_eq!(t[1..], [Tr::Apply { name: "HitRow".into(), target: mob, life: 1000 }]);
        assert_eq!(additions::variable(&fx.t.w, mob, "HitRow", "HitRow_atk1_down"), Some(3));
        assert_eq!(st(&fx, mob).min_atk1_skill, -3);
        fx.t.advance(1001).await;
        assert_eq!(st(&fx, mob).min_atk1_skill, 0);
    }

    #[test]
    fn hit_row_try_cast_no_rapier() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2246, pc, mob, 1).0, -5);
    }
}
