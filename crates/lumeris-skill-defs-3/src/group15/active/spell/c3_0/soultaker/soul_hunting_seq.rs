//! Soul Taker skill 2545: the follow-up of Soul Hunting (2544), dark area magic that also restores the caster.

use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::numcast::{cast_i32_f32, cast_u32_f32};
use lumeris_map_core::combat::damage::{AttackResult, magic_attack_6};
use lumeris_map_core::combat::skill_util::show_vessel;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

const FACTOR: [f32; 6] = [0.0, 3.0, 12.0, 3.0, 17.0, 14.0];
const HP_HEAL: [f32; 6] = [0.0, 2.0, 1.0, 2.0, 1.0, 1.45];
const MPSP_HEAL: [f32; 6] = [0.0, 0.02, 0.04, 0.02, 0.05, 0.03];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Takes the valid attack targets of `area(d, 100, true)`; without Sacrifice the caster heals
/// `(max_matk + max_atk1) * {0,2,1,2,1,1.45}[lv]` HP and `* {0,.02,.04,.02,.05,.03}[lv]` SP and MP (vessel shown);
/// dark magic `{0,3,12,3,17,14}[lv]` on the targets. RNG: the `magic_attack_6` draws per target.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level above 5 is not in the skill data (max 5); such a level does nothing
    let l = usize::from(lv);
    let (Some(&factor), Some(&hp_k), Some(&mpsp_k)) = (FACTOR.get(l), HP_HEAL.get(l), MPSP_HEAL.get(l)) else { return };
    let list = area::targets(w, s, d, 100, true);
    if !additions::has(w, s, "Sacrifice")
        && let Ok(a) = w.actor_mut(s)
    {
        let v = (i32::from(a.status.max_matk) + i32::from(a.status.max_atk1)) as f32;
        let (hp, mpsp) = (cast_u32_f32(v * hp_k), cast_u32_f32(v * mpsp_k));
        a.hp = a.hp.saturating_add(hp).min(a.max_hp);
        // SP/MP are clamped after the add, so they never exceed the max
        a.sp = a.sp.saturating_add(mpsp).min(a.max_sp);
        a.mp = a.mp.saturating_add(mpsp).min(a.max_mp);
        let (hp, mpsp) = (cast_i32_f32(v * hp_k), cast_i32_f32(v * mpsp_k));
        show_vessel(w, s, -hp, -mpsp, -mpsp, AttackResult::Hit);
    }
    magic_attack_6(w, s, &list, arg, Element::Dark, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    fn setup(fx: &mut SkillFixture) {
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.max_matk, a.status.max_atk1) = (300, 200);
            (a.hp, a.max_hp, a.sp, a.max_sp, a.mp, a.max_mp) = (100, 5000, 10, 100, 10, 100);
        }
    }

    /// lv 4 PC→mob, heal value 500: HP +500, SP/MP +25; Dark 17 on the mob.
    #[test]
    fn soul_hunting_seq_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        setup(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2545, 4, pc, mob), 0);
        assert_eq!(fx.trace()[1], Tr::Magic { n: 1, element: Element::Dark as u8, k: 17.0 });
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.hp, a.sp, a.mp)).ok(), Some((600, 35, 35)));
        assert_eq!(fx.rng_args(), [(0, 300), (0, 6000)], "matk draw spans 0..max_matk");
        fx.check_clean("2545");
    }

    /// SP/MP are clamped after the add: at 90/100 a +25 stops at 100.
    #[test]
    fn soul_hunting_seq_sp_mp_clamped_after_add() {
        let mut fx = SkillFixture::new();
        setup(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.sp, a.mp) = (90, 90);
        }
        run(&mut fx, 2545, 4, pc, mob);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.sp, a.mp)).ok(), Some((100, 100)));
    }
}
