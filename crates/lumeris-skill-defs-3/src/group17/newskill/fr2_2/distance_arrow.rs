//! Distance Arrow: a stabbing arrow shot.
//! Registered ids: 2206.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::pc_arrow_down;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::weapon_element;

/// `check_pc_bow_and_arrow` for one arrow (shared with `wind_arrow`).
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    super::wind_arrow::try_cast(w, s, d, arg)
}

/// One arrow down; STAB `physical_attack_1` with the weapon element and factor 1.5.
/// RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    pc_arrow_down(w, s, 1);
    arg.attack_type = AttackType::Stab as u8;
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, 1.5);
}

#[cfg(test)]
mod tests {
    #[test]
    fn distance_arrow_lv1_trace() {
        super::super::wind_arrow::tests::check(2206, 1, 0, 1.5);
    }
}
