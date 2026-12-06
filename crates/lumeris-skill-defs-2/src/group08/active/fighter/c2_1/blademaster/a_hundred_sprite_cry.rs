//! Blademaster multi-hit slash.
//! Registered ids: 2235.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::behead_skill;
use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{job_skill, weapon_element};

const FACTORS: [f32; 7] = [0f32, 1.7, 1.8, 1.9, 2.0, 2.1, 2.5];
const TIMES: [usize; 7] = [0, 3, 3, 4, 4, 5, 10];

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    behead_skill::try_cast(w, s, d)
}

/// A non-PC caster always uses level 5. Hits `d` `TIMES[lv]` times at `FACTORS[lv]` (slash, `delay_rate` 4.5); a PC
/// with skill 1117 adds `0.3 + 0.1*max(dual, main)` and opens combo 2534. RNG: [`physical_attack_2` draws per hit].
// a level past the tables (7 and up) does nothing
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lv = if w.pc(s).is_ok() { lv } else { 5 };
    let (Some(&base), Some(&times)) = (FACTORS.get(usize::from(lv)), TIMES.get(usize::from(lv))) else { return };
    let mut f = base;
    if let Some((dual, main)) = job_skill(w, s, 1117) {
        f += 0.3f32 + 0.1f32 * f32::from(dual.max(main));
        set_next_combo_skill(w, s, 2534);
    }
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Slash as u8;
    arg.delay_rate = 4.5f32;
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &vec![d; times], arg, element, f);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 2: 3 hits at 1.8, `delay_rate` 4.5.
    #[test]
    fn a_hundred_sprite_cry_lv2_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, arg) = cast(&mut fx, 2235, pc, mob, 2);
        assert_eq!(r, 0);
        assert!((arg.delay_rate - 4.5).abs() < f32::EPSILON);
        assert!(matches!(fx.trace()[0], Tr::Phys { n: 3, atk_bonus, .. } if (atk_bonus - 1.8).abs() < 1e-6));
    }

    /// A mob caster always uses level 5: 5 hits at 2.1.
    #[test]
    fn a_hundred_sprite_cry_mob_lv5() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2235, mob, pc, 1);
        assert!(matches!(fx.trace()[0], Tr::Phys { n: 5, atk_bonus, .. } if (atk_bonus - 2.1).abs() < 1e-6));
    }

    #[test]
    fn a_hundred_sprite_cry_try_cast_invalid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2235, pc, pc, 1).0, -14);
    }
}
