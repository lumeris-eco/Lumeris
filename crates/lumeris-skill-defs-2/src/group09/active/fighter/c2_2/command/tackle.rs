//! Command skill 2137: a tackle that pushes the target back.
//! Registered ids: 2137.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::a_shi_ba_ra_i::martial_art_3;
use crate::group09::active::fighter::c2_2::bountyhunter::slash::{at, weapon_element};

const BASE: [f32; 6] = [0.0, 1.1, 1.15, 1.2, 1.25, 1.3];
const MARTIAL: [f32; 6] = [0.0, 1.82, 1.94, 2.08, 2.20, 2.34];

/// Always castable; `proc` checks the target.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Picks the factor table (`MARTIAL` with skill 125 at level 3 in `skills2`/`skills_reserve`, else `BASE`); one
/// physical attack on `d` with the weapon element; `push_back(d, 1+lv)`. RNG: [`physical_attack_1` draws].
// A non-PC caster uses the base table.
// security: `try_cast` does not check the target, so a hostile target is required here; otherwise the skill would hit
// or push the caster or a friendly PC.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !lumeris_map_core::combat::skill_util::check_valid_attack_target(w, s, d) {
        return;
    }
    let table = if martial_art_3(w, s) { &MARTIAL } else { &BASE };
    let factor = at(table, lv).unwrap_or(0.0);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    push_back(w, s, d, 1 + i32::from(lv));
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn tackle_lv2_martial_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills_reserve.insert(125, sk(125, 3));
        }
        assert_eq!(fx.cast(entry(2137), pc, mob, 2), 0);
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&phys_tr(1, 1.94, 1)));
        assert!(tr.contains(&Tr::PushBack { n: 3 }));
    }
}
