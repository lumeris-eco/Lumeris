//! Gunner skill Vital Shot: a shot that may lower hit and avoid and slow the target.
//! Registered ids: 2418.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::move_speed_down};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use super::fast_draw::{rh_ok, weapon_element};
use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const FLAGS: [BuffFlag; 4] = [BuffFlag::ShortHitDown, BuffFlag::LongHitDown, BuffFlag::ShortDodgeDown, BuffFlag::LongDodgeDown];

/// Requires a valid attack target and a GUN/DUALGUN/RIFLE/BOW or an RH2 item, else -5.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let valid = d.is_some_and(|d| check_valid_attack_target(w, s, d));
    if valid && rh_ok(w, s, &[ItemType::GUN, ItemType::DUALGUN, ItemType::RIFLE, ItemType::BOW]) { 0 } else { -5 }
}

/// One `physical_attack_1` on `d`, k `2.1+0.1·lv`; `rnd(0, 99) < 25+5·lv` puts "VitalShot" on `d` for 15000 ms; a
/// `SlowFoot` addition roll at `20+5·lv` → `move_speed_down` for `4000+500·lv` ms.
/// RNG: [`physical_attack_1` draws] → the debuff roll `rnd(0, 99)` → the slow roll `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 2.1f32 + 0.1f32 * f32::from(lv);
    let (rate_down, rate_slow) = (25 + 5 * i32::from(lv), 20 + 5 * i32::from(lv));
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, factor);
    // first roll: the debuff
    if w.rnd(0, 99) < rate_down {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "VitalShot", 15000, 15000, beh));
    }
    // second roll: the slow
    if can_addition_apply_default(w, s, d, DefaultAdditions::SlowFoot, rate_slow) {
        let b = move_speed_down(w, arg.skill.clone(), d, 4000 + 500 * i32::from(lv));
        additions::apply(w, d, b);
    }
}

/// `(variable, *_skill field)` of the four debuffs.
const STATS: [(&str, var_stat::Field); 4] = [
    ("VitalShot_hit_melee", |s| &mut s.hit_melee_skill),
    ("VitalShot_hit_ranged", |s| &mut s.hit_ranged_skill),
    ("VitalShot_avoid_melee", |s| &mut s.avoid_melee_skill),
    ("VitalShot_avoid_ranged", |s| &mut s.avoid_ranged_skill),
];

/// Lowers each stat by a share of its base value and sets the four flags, BC.
// The changes are added to the `*_skill` fields (and removed at the end), so other buffs' shares survive.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = u8::try_from(lv_index(c)).map_or(0.0, f32::from);
    let Ok(x) = w.actor(a) else { return };
    let st = &x.status;
    let base = [
        (st.hit_melee, 0.05f32 + 0.1f32 * l),
        (st.hit_ranged, 0.13f32 + 0.09f32 * l),
        (st.avoid_melee, 0.1f32 + 0.02f32 * l),
        (st.avoid_ranged, 0.09f32 + 0.03f32 * l),
    ];
    for ((name, f), (b, k)) in STATS.into_iter().zip(base) {
        let v = cast_i32_f32(f32::from(b) * k).wrapping_neg();
        c.set_var(name, v);
        add(w, a, f, v);
    }
    for f in FLAGS {
        flag(w, a, f, true);
    }
    bc(w, a, true);
}

/// Removes the stored changes and clears the flags, BC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    for (name, f) in STATS {
        add(w, a, f, c.var(name).wrapping_neg());
    }
    for f in FLAGS {
        flag(w, a, f, false);
    }
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, cast, run};

    #[test]
    fn vital_shot_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2418, 1, pc, mob), -5);
    }

    /// lv 1: draw 29 (< 30) applies VitalShot, addition draw 24 (< 25) a 4500 ms slow; hit_melee 100 → -15.
    #[test]
    fn vital_shot_lv1_keeps_other_hit() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.hit_melee = 100;
            a.status.hit_melee_skill = 7;
        }
        fx.script(PHYS.into_iter().chain([29, 24]));
        run(&mut fx, 2418, 1, pc, mob);
        let tr = fx.trace();
        assert_eq!(tr[1], Tr::Apply { name: "VitalShot".into(), target: mob, life: 15000 });
        assert_eq!(tr[2], Tr::Apply { name: "MoveSpeedDown".into(), target: mob, life: 4500 });
        // the change is added, so the other 7 points stay
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.hit_melee_skill), Ok(7 - 15));
        additions::remove(&mut fx.t.w, mob, "VitalShot");
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.hit_melee_skill), Ok(7));
        fx.rng_args();
    }
}
