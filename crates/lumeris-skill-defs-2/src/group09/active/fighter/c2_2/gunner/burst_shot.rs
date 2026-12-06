//! Gunner skill Burst Shot: three shots on one target that may lower its hit rate.
//! Registered ids: 2288.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{can_addition_apply, check_pc_gun_and_bullet};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

use super::bullet_dance::spend_bullets;
use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

const FIELDS: [(&str, var_stat::Field); 2] =
    [("BurstShot_hit_melee", |s| &mut s.hit_melee_skill), ("BurstShot_hit_ranged", |s| &mut s.hit_ranged_skill)];

/// Requires a gun and 3 bullets.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_gun_and_bullet(w, s, 3)
}

/// Spends 3 bullets; `arg_type = Attack`, `delay_rate = 4.5`; one `physical_attack_2` on `[d; 3]`, k `1+0.1·lv`;
/// then a `can_addition_apply("BurstShot", 5·lv)` success puts "BurstShot" on `d` for 15000 ms.
/// RNG: [`physical_attack_2` draws] × 3 → one `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    spend_bullets(w, s, 3);
    let factor = 1.0f32 + 0.1f32 * f32::from(lv);
    arg.arg_type = SkillArgType::Attack;
    arg.delay_rate = 4.5;
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &[d; 3], arg, element, factor);
    // the addition roll comes after the physical draws
    if can_addition_apply(w, s, d, "BurstShot", 5 * i32::from(lv)) {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "BurstShot", 15000, 15000, beh));
    }
}

/// Both hit stats −20.
// The debuff adds −20 and removes exactly that at the end, so every other hit bonus survives it.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, -20), (FIELDS[1].0, FIELDS[1].1, -20)]);
}

/// Removes the stored hit changes.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 2: three hits k 1.2; draw 9 < 10 applies the debuff; another hit bonus of +5 survives it.
    #[tokio::test(start_paused = true)]
    async fn burst_shot_keeps_other_hit_bonuses() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().repeat(3).into_iter().chain([9]));
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.hit_melee_skill = 5;
        }
        let mut arg = fx.arg(2288, 2, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 2));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&Tr::Phys { n: 3, element: 0, atk_bonus: 1.2, def_type: 0, overload: 2 }));
        assert_eq!(tr.last(), Some(&Tr::Apply { name: "BurstShot".into(), target: mob, life: 15000 }));
        let hit = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.hit_melee_skill, a.status.hit_ranged_skill));
        assert_eq!(hit(&fx), Ok((-15, -20)));
        fx.t.advance(15_001).await;
        assert_eq!(hit(&fx), Ok((5, 0)));
    }

    #[test]
    fn burst_shot_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2288), fx.pc, fx.mob, 1), -5);
    }
}
