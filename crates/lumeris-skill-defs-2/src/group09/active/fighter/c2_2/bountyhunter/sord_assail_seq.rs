//! Bounty Hunter skill 2397: one hit of the 2396 sword chain; the hits from the fourth on are stronger.
//! Registered ids: 2397.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::slash::weapon_element;

/// Always castable; `proc` checks the target.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// aspd −800 for the duration of the hit; sets the arg type to Attack; `k = 2.0+0.4*lv` (`4.5+0.9*lv` from the 4th
/// hit); the first hit (count 0) deals no damage; 1 s stiff; `sword_a_count += 1`.
/// RNG: [`physical_attack_1` draws] unless the count is 0.
// security: `try_cast` does not check the target, so a hostile target is required here; otherwise the skill would hit
// or debuff the caster or a friendly PC.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !lumeris_map_core::combat::skill_util::check_valid_attack_target(w, s, d) {
        return;
    }
    let Ok(a) = w.actor_mut(s) else { return };
    a.status.aspd_skill = a.status.aspd_skill.wrapping_sub(800);
    let count = a.sword_a_count;
    arg.arg_type = SkillArgType::Attack;
    let factor = if count < 3 { 2.0f32 + 0.4f32 * f32::from(lv) } else { 4.5f32 + 0.9f32 * f32::from(lv) };
    if count != 0 {
        let element = weapon_element(w, s);
        physical_attack_1(w, s, d, arg, element, factor);
    }
    let b = stiff(w, arg.skill.clone(), d, 1000);
    additions::apply(w, d, b);
    if let Ok(a) = w.actor_mut(s) {
        a.status.aspd_skill = a.status.aspd_skill.wrapping_add(800);
        a.sword_a_count = a.sword_a_count.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// Count 0: no damage, only the stiff, count 1; aspd restored.
    #[test]
    fn sord_assail_seq_first_hit_is_empty() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2397, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "Stiff".into(), target: mob, life: 1000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.sword_a_count, a.status.aspd_skill)), Ok((1, 0)));
    }

    /// Count 3: the strong factor 4.5+0.9*lv.
    #[test]
    fn sord_assail_seq_fourth_hit_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.sword_a_count = 3;
        }
        let mut arg = fx.arg(2397, 2, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 2));
        fx.rng_args();
        assert_eq!(fx.trace().first(), Some(&phys_tr(1, 4.5f32 + 0.9f32 * 2.0, 1)));
    }
}
