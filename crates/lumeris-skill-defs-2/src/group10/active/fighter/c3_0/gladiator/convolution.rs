//! Gladiator skill Convolution: a spin that pushes back and may slow everything around the caster.
//! Registered ids: 2503.

use lumeris_map_core::combat::additions::{self, concrete::slow_foot};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, SkillList, can_addition_apply_default, lvmax, push_back};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `factor = 1.3+0.5·lv + 3.0 + (level of skill 2116)`; slow rate `20 + 5·(level of skill 2354)` (reserve and
/// dual-job only); for every valid target of a 200-unit area around the caster: `push_back(s, act, 3)`, then a
/// `SlowFoot` addition roll at the rate → `slow_foot` for `750+250·lv` ms; then one `physical_attack_2` on the list.
/// RNG: per target [`push_back` draws] → one `rnd(0, 99)` → [`physical_attack_2` draws].
// A non-PC caster uses level 5 and counts its learned levels as 0.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let pc = w.pc(s).ok();
    let level = if pc.is_some() { lv } else { 5 };
    let whirlwind = pc.map_or(0, |p| lvmax(p, 2116, &[SkillList::Skills2_1, SkillList::SkillsReserve]));
    let factor = 1.3f32 + 0.5f32 * f32::from(level) + (3.0f32 + f32::from(whirlwind));
    // intentional: Gravity Wave counts only from the reserve and dual-job skills; a level in `Skills2_1` adds nothing
    let gravity = pc.map_or(0, |p| lvmax(p, 2354, &[SkillList::SkillsReserve]));
    let rate = 20 + 5 * i32::from(gravity);
    let life = 750 + 250 * i32::from(level);
    let list = area::targets(w, s, s, 200, false);
    for &act in &list {
        push_back(w, s, act, 3);
        // one draw per target, after its push-back
        if can_addition_apply_default(w, s, act, DefaultAdditions::SlowFoot, rate) {
            let b = slow_foot(w, arg.skill.clone(), act, life);
            additions::apply(w, act, b);
        }
    }
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_db::skill::Skill;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::run;

    /// Runs lv 1 with the mob as the only target and a scripted tail; returns the trace.
    fn lv1(fx: &mut SkillFixture, script: Vec<i32>) -> Vec<Tr> {
        fx.script(script);
        let (pc, mob) = (fx.pc, fx.mob);
        run(fx, 2503, 1, pc, mob);
        fx.trace()
    }

    /// lv 1 without learned skills: k = 1.8 + 3.0, slow rate 20.
    #[test]
    fn convolution_lv1_trace() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        // `push_back` draws nothing (the mob is east of the PC); roll 19 < 20 → 1000 ms slow foot; physical draws
        let tr = lv1(&mut fx, vec![19, 6, 10, 40, 17, 0, 6000]);
        assert!(tr.contains(&Tr::Apply { name: "SlowFoot".into(), target: mob, life: 1000 }));
        assert!(tr.iter().any(|t| matches!(t, Tr::Phys { n: 1, atk_bonus, .. } if *atk_bonus == 1.3f32 + 0.5f32 + 3.0f32)));
        fx.rng_args();
    }

    /// Gravity Wave in `Skills2_1` does not raise the 20 % slow rate (roll 20 fails).
    #[test]
    fn convolution_main_gravity_wave_ignored() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2_1.insert(2354, Skill { level: 5, ..Skill::default() });
        }
        let tr = lv1(&mut fx, vec![20, 6, 10, 40, 17, 0, 6000]);
        assert!(!tr.iter().any(|t| matches!(t, Tr::Apply { name, .. } if name == "SlowFoot")));
        fx.rng_args();
    }

    /// A mob caster does not panic and uses level 5.
    #[test]
    fn convolution_non_pc_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        // nobody in range: no push-back, addition or physical draws
        for a in [pc, partner] {
            if let Ok(a) = fx.t.w.actor_mut(a) {
                a.x = 30000;
            }
        }
        run(&mut fx, 2503, 1, mob, mob);
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Phys { atk_bonus, .. } if *atk_bonus == 1.3f32 + 2.5f32 + 3.0f32)));
    }
}
