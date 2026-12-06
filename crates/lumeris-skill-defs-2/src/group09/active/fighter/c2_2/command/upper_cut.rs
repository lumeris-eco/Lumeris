//! Command skill 2359: an uppercut that knocks the target back and can stun it.
//! Registered ids: 2359.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::a_shi_ba_ra_i::martial_art_3;
use crate::group09::active::fighter::c2_2::bountyhunter::slash::{at, weapon_element};

const BASE: [f32; 6] = [0.0, 1.2, 1.6, 2.0, 2.4, 2.8];
const MARTIAL: [f32; 6] = [0.0, 1.56, 2.08, 2.6, 3.12, 3.64];

/// Always castable; `proc` checks the target.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Picks the factor table (`MARTIAL` with skill 125 at level 3 in `skills2`/`skills_reserve`, else `BASE`); one
/// physical attack on `d` with the weapon element; `push_back(d, 3)`; then `rnd(0, 99) < 15+5*lv` → 1.5 s stun, with
/// no resistance check. RNG: [`physical_attack_1` draws] → one stun roll.
// A non-PC caster uses the base table.
// security: `try_cast` does not check the target, so a hostile target is required here; otherwise the skill would hit
// or stun the caster or a friendly PC.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !lumeris_map_core::combat::skill_util::check_valid_attack_target(w, s, d) {
        return;
    }
    let table = if martial_art_3(w, s) { &MARTIAL } else { &BASE };
    let factor = at(table, lv).unwrap_or(0.0);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    push_back(w, s, d, 3);
    if w.rnd(0, 99) < 15 + 5 * i32::from(lv) {
        let b = stun(w, arg.skill.clone(), d, 1500);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 1: physical attack at factor 1.2, push-back 3, draw 19 < 20 stuns for 1500 ms.
    #[test]
    fn upper_cut_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().into_iter().chain([19]));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(entry(2359), pc, mob, 1), 0);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&phys_tr(1, 1.2, 1)));
        assert!(tr.contains(&Tr::PushBack { n: 3 }));
        assert_eq!(tr.last(), Some(&Tr::Apply { name: "Stun".into(), target: mob, life: 1500 }));
    }
}
