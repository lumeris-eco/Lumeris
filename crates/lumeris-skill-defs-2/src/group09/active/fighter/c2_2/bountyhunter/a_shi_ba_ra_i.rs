//! Bounty Hunter skill 2136: a weapon strike that can stiffen the target.
//! Registered ids: 2136.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use super::slash::{self, at, weapon_element};

const RATE: [i32; 7] = [0, 5, 10, 15, 20, 25, 30];

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// True when a PC caster has skill 125 (martial art damage up) at level 3 in `skills2` or `skills_reserve`.
// A mob or partner caster has no skill lists, so it never gets the bonus.
pub(crate) fn martial_art_3(w: &World, s: ActorKey) -> bool {
    w.pc(s).is_ok_and(|p| [&p.skills2, &p.skills_reserve].iter().any(|d| d.get(&125).is_some_and(|k| k.level == 3)))
}

/// One physical attack with the weapon element at `k = 0.9+0.1*lv` (`1.32+0.1*lv` with skill 125 at level 3), then
/// a stiff roll at rate `{0,5,…,30}[lv]` → 10 s stiff. RNG: [`physical_attack_1` draws] → one `rnd(0, 99)` roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = if martial_art_3(w, s) { 1.32f32 + 0.1f32 * f32::from(lv) } else { 0.9f32 + 0.1f32 * f32::from(lv) };
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stiff, at(&RATE, lv).unwrap_or(0)) {
        let b = stiff(w, arg.skill.clone(), d, 10000);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 2: physical attack at factor 1.1, then the stiff roll at rate 10: draw 9 applies a 10 s stiff.
    #[test]
    fn a_shi_ba_ra_i_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().into_iter().chain([9]));
        assert_eq!(fx.cast(entry(2136), fx.pc, fx.mob, 2), 0);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let mob = fx.mob;
        assert_eq!(fx.trace(), [phys_tr(1, 0.9f32 + 0.1f32 * 2.0, 1), Tr::Apply { name: "Stiff".into(), target: mob, life: 10000 }]);
    }

    /// A partner caster has no skill lists: no crash, base factor.
    #[test]
    fn a_shi_ba_ra_i_hard_cast_non_pc_caster() {
        let mut fx = SkillFixture::new();
        fx.script(phys_npc().into_iter().chain([99]));
        let (p, mob) = (fx.partner, fx.mob);
        let mut arg = fx.arg(2136, 1, p, mob);
        fx.t.step(|w| super::proc(w, p, mob, &mut arg, 1));
        assert_eq!(fx.trace().first(), Some(&phys_tr(1, 0.9f32 + 0.1f32, 1)));
    }

    #[test]
    fn a_shi_ba_ra_i_try_cast_needs_an_enemy() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2136), fx.pc, fx.pc, 1), -14);
    }
}
