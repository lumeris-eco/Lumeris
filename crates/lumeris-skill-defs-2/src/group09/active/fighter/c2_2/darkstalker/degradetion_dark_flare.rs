//! Dark Stalker skill Degradetion Dark Flare: a magic hit that may leave a damage-over-time debuff.
//! Registered ids: 3289, 3290.

use std::any::Any;

use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, concrete::default_buff_period};
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::damage::{fix_attack_1, magic_attack_1};
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::kit::ground;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::{at, is_boss, weapon_element};

const FACTORS: [f32; 4] = [0.0, 0.94, 1.04, 1.09];

/// Always castable; `proc` checks the target.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One `magic_attack_1` on `d` at the weapon element and `FACTORS[lv]`; then a non-boss target that passes
/// `can_addition_apply("DegradetionDarkFlare", 5+10·lv)` gets "DegradetionDarkFlareBuff" (20000 ms, period 2000).
/// RNG: [`magic_attack_1` draws] → the addition roll. Levels above 3 use the lv 3 factor.
// security: a hostile target is required, so the skill never hits or debuffs the caster or a friendly PC.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !lumeris_map_core::combat::skill_util::check_valid_attack_target(w, s, d) {
        return;
    }
    let factor = at(&FACTORS, lv).unwrap_or(0.0);
    let element = weapon_element(w, s);
    magic_attack_1(w, s, d, arg, element, factor);
    // the addition roll comes after the magic draws
    if can_addition_apply(w, s, d, "DegradetionDarkFlare", 5 + 10 * i32::from(lv)) && !is_boss(w, d) {
        let mut b = default_buff_period(arg.skill.clone(), "DegradetionDarkFlareBuff", 20000, 2000);
        b.beh.push(Box::new(Flare { s, arg: arg.partial_clone() }));
        additions::apply(w, d, b);
    }
}

/// Damage over time of "DegradetionDarkFlareBuff".
struct Flare {
    s: ActorKey,
    arg: SkillArg,
}

impl Behavior for Flare {
    /// Every period: a fixed hit of `max_hp · 0.015` (truncated to u32) from the caster, then SKILL from `d`.
    fn update(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        let Some(max) = w.resolve(a).map(|x| x.actor.max_hp) else { return };
        let lost = cast_u32_f32(max as f32 * 0.015f32);
        let element = weapon_element(w, self.s);
        fix_attack_1(w, self.s, a, &mut self.arg, element, lost as f32);
        ground::send_skill(w, a, &self.arg, false);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 9 uses the lv 3 factor; addition rate 95 hits with draw 94; the DoT deals 1000·0.015 truncated = 15.
    #[tokio::test(start_paused = true)]
    async fn degradetion_dark_flare_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().into_iter().chain([94]));
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.max_hp = 1000;
        }
        let mut arg = fx.arg(3289, 9, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 9));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        fx.script([6000]);
        fx.t.advance(2_001).await;
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Magic { n: 1, element: 0, k: 1.09 });
        assert!(tr.contains(&Tr::Apply { name: "DegradetionDarkFlareBuff".into(), target: mob, life: 20000 }));
        assert!(tr.contains(&Tr::Fix { dmg: 15 }));
    }
}
