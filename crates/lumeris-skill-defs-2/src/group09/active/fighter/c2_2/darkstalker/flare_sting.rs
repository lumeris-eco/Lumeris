//! Dark Stalker skill Flare Sting: a physical hit that may chain into skill 2404.
//! Registered ids: 2403.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::{at, is_boss, weapon_element};

const FACTORS: [f32; 6] = [0.0, 4.0, 4.25, 4.5, 4.75, 5.0];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One `physical_attack_1` on `d` at the weapon element and `FACTORS[lv]`. When the hit left a damage entry, a roll
/// `rnd(0, 99) < 25+5·lv` (drawn first), a positive first damage value and a non-boss target queue an auto-cast of
/// 2404 at the same level after 3000 ms. RNG: [`physical_attack_1` draws] → the chain roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = at(&FACTORS, lv).unwrap_or(0.0);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    let Some(&hp0) = arg.hp.first() else { return };
    // the chain roll comes after the physical draws
    if w.rnd(0, 99) < 25 + 5 * i32::from(lv) && hp0 > 0 && !is_boss(w, d) {
        arg.auto_cast.push(create_auto_cast_info(2404, lv, 3000, 0xFF, 0xFF));
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 1: physical k 4.0; a damaging hit and draw 29 < 30 queue skill 2404.
    #[test]
    fn flare_sting_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().into_iter().chain([29]));
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2403, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(fx.trace(), [phys_tr(1, 4.0, 1)]);
        let queued = arg.hp.first().is_some_and(|&h| h > 0);
        assert_eq!(arg.auto_cast.iter().map(|a| (a.skill_id, a.delay)).collect::<Vec<_>>(), if queued { vec![(2404, 3000)] } else { vec![] });
    }
}
