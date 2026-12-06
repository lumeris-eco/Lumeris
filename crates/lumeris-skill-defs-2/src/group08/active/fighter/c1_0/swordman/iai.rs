//! Swordman skill Iai: a draw slash that opens combo skills.
//! Registered ids: 2115.
//!
//! Also holds `iai_proc`, the body shared by Iai, Iai2 and Iai3.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_skill::kit::common::has_weapon;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{job_skill, weapon_element};

/// The combo ids a 1117 learner opens, in this order.
const COMBO_1117: [u32; 9] = [2401, 2235, 2527, 2233, 2234, 2231, 2134, 2232, 2534];

/// The Iai/Iai2/Iai3 body: needs a weapon; SLASH, `f = base + 0.3*lv`; a PC with 1117 opens `COMBO_1117` and adds
/// `3 + max(dual, main)`; then `next` is opened and one physical attack at `f` hits. RNG: [physical attack draws].
pub(crate) fn iai_proc(
    w: &mut World,
    s: ActorKey,
    d: ActorKey,
    arg: &mut SkillArg,
    lv: u8,
    base: f32,
    next: Option<u32>,
) {
    if !has_weapon(w, s) {
        return;
    }
    arg.attack_type = AttackType::Slash as u8;
    let mut f = base + 0.3f32 * f32::from(lv);
    if let Some((dual, main)) = job_skill(w, s, 1117) {
        for id in COMBO_1117 {
            set_next_combo_skill(w, s, id);
        }
        f += 3f32 + f32::from(dual.max(main));
    }
    if let Some(id) = next {
        set_next_combo_skill(w, s, id);
    }
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, f);
}

/// -5 without a weapon.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if has_weapon(w, s) { 0 } else { -5 }
}

/// `iai_proc(1.1, combo 2201)`. RNG: [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    iai_proc(w, s, d, arg, lv, 1.1f32, Some(2201));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn iai_mob_caster_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2115, mob, pc, 1);
        assert_eq!(arg.attack_type, AttackType::Slash as u8);
        assert!(matches!(fx.trace()[..], [Tr::Phys { n: 1, atk_bonus, .. }] if (atk_bonus - 1.4).abs() < 1e-6));
    }

    #[test]
    fn iai_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2115, pc, mob, 1).0, -5);
    }
}
