//! Machinery passive: hit up against machine-type mobs.
//! Registered ids: 507.

use lumeris_map_core::combat::additions::concrete::some_type_hit_up;
use lumeris_skill::prelude::*;

use super::mci_dam_up::mci;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `some_type_hit_up("MciHitUp")` on `d` with the MACHINE types at `VALUES[lv]` (0, 3, 6, 9, 12, 15).
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    mci(w, d, lv, some_type_hit_up(arg.skill.clone(), "MciHitUp"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn mci_hit_up_lv4_trace() {
        crate::group06::active::backpackers::c2_2::machinery::mci_dam_up::tests::check_mci(507, "MciHitUp");
    }
}
