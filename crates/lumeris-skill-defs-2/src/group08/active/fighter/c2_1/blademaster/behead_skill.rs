//! Shared check and attack of the blademaster behead skills.
//! Not registered itself: each behead skill calls these with its own bonus mob type.

use lumeris_db::mob::MobType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{job_skill, weapon_element};

/// A valid attack target, else -14.
pub(crate) fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// `f` is 4.1 on a mob of exactly `mob_type`, else 2.1, plus `0.3*lv`; a
/// PC with skill 1117 opens combo 2238; one physical attack at `f`. RNG: [`physical_attack_1` draws].
pub(crate) fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_type: MobType) {
    let hit = w.resolve(d).and_then(|a| a.actor.as_mob()?.base_data.as_ref().map(|b| b.mob_type == mob_type));
    let f = if hit == Some(true) { 4.1f32 } else { 2.1f32 } + 0.3f32 * f32::from(lv);
    if job_skill(w, s, 1117).is_some() {
        set_next_combo_skill(w, s, 2238);
    }
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, f);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// The fixture mob is not an INSECT: `a_earth_angry` lv 1 hits at 2.1 + 0.3.
    #[test]
    fn behead_skill_factor_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2134, pc, mob, 1).0, 0);
        fx.rng_args();
        assert!(matches!(fx.trace()[..], [Tr::Phys { n: 1, atk_bonus, .. }] if (atk_bonus - 2.4).abs() < 1e-6));
    }

    /// An INSECT mob gives `a_earth_angry` 4.1 + 0.3*lv; INSECT_BOSS does not (exact match).
    #[test]
    fn behead_skill_race_bonus() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        let data = lumeris_db::mob::MobData { mob_type: MobType::INSECT, ..Default::default() };
        let m = fx.t.w.actor_mut(mob).ok().and_then(|a| a.as_mob_mut()).expect("mob");
        m.base_data = Some(std::sync::Arc::new(data));
        cast(&mut fx, 2134, pc, mob, 2);
        fx.rng_args();
        assert!(matches!(fx.trace()[..], [Tr::Phys { n: 1, atk_bonus, .. }] if (atk_bonus - 4.7).abs() < 1e-6));
    }

    #[test]
    fn behead_skill_try_cast_invalid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2134, pc, pc, 1).0, -14);
    }
}
