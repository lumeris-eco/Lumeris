//! Gunner skill Bullet Dance: eight shots at random targets around the caster.
//! Registered ids: 2363.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{check_pc_gun_and_bullet, pc_bullet_down};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

const BULLETS: i32 = 8;

/// Requires a gun and 8 bullets (-5 / -35 / -56 on failure).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_gun_and_bullet(w, s, BULLETS)
}

/// `n` one-bullet deletes when the PC holds a gun and at least `n` bullets (shared with `burst_shot`).
pub(crate) fn spend_bullets(w: &mut World, s: ActorKey, n: i32) {
    if check_pc_gun_and_bullet(w, s, n) == 0 {
        for _ in 0..n {
            pc_bullet_down(w, s, 1);
        }
    }
}

/// Spends 8 bullets; with any valid target in a 200-unit area around the caster, 8 picks `list[rnd(0, n-1)]`;
/// `arg_type = Attack`, `delay_rate = 4.5`; one `physical_attack_2` on the picks, k `0.75+0.25·lv`.
/// RNG: `rnd(0, n-1)` × 8 → [`physical_attack_2` draws] per pick.
// `rnd` includes its upper bound, so every target, the last one too, can be picked.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    spend_bullets(w, s, BULLETS);
    let factor = 0.75f32 + 0.25f32 * f32::from(lv);
    let list = area::targets(w, s, s, 200, false);
    let Ok(last) = i32::try_from(list.len()) else { return };
    if last == 0 {
        return;
    }
    let mut picks = Vec::with_capacity(8);
    for _ in 0..8 {
        // the pick draws come before any damage draw
        let i = w.rnd(0, last - 1);
        picks.extend(usize::try_from(i).ok().and_then(|i| list.get(i)));
    }
    arg.arg_type = SkillArgType::Attack;
    arg.delay_rate = 4.5;
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &picks, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// One target: eight picks of index 0, eight physical hits with k 1.0.
    #[test]
    fn bullet_dance_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0; 8].into_iter().chain(phys1().repeat(8)));
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2363, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args()[..8], [(0, 0); 8]);
        assert_eq!(fx.trace().last(), Some(&Tr::Phys { n: 8, element: 0, atk_bonus: 1.0, def_type: 0, overload: 2 }));
    }

    #[test]
    fn bullet_dance_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2363), fx.pc, fx.mob, 1), -5);
    }
}
