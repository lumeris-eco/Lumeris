//! Fire Arrow: a Fire arrow shot.
//! Registered ids: 2144.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::pc_arrow_down;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::add_same_actor;

/// `check_pc_bow_and_arrow` for one arrow (shared with `wind_arrow`).
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    super::wind_arrow::try_cast(w, s, d, arg)
}

/// One arrow down; `args2` is cloned before the hit; Fire `physical_attack_1` with factor 1 + 0.5 * lv;
/// `add_same_actor(args2)` merges the empty clone (no-op). RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_arrow_down(w, s, 1);
    let args2 = arg.partial_clone();
    physical_attack_1(w, s, d, arg, Element::Fire, 1.0f32 + 0.5f32 * f32::from(lv));
    add_same_actor(arg, &args2);
}

#[cfg(test)]
mod tests {
    #[test]
    fn fire_arrow_lv1_trace() {
        super::super::wind_arrow::tests::check(2144, 1, 1, 1.5);
    }
}
