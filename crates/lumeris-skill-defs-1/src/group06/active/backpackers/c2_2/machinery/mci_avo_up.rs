//! Machinery passive: avoid up against machine-type mobs.
//! Registered ids: 508.

use lumeris_map_core::combat::additions::concrete::some_type_avo_up;
use lumeris_skill::prelude::*;

use super::mci_dam_up::mci;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `some_type_avo_up("MciAvoUp")` on `d` with the MACHINE types at `VALUES[lv]` (0, 3, 6, 9, 12, 15).
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    mci(w, d, lv, some_type_avo_up(arg.skill.clone(), "MciAvoUp"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn mci_avo_up_lv4_trace() {
        crate::group06::active::backpackers::c2_2::machinery::mci_dam_up::tests::check_mci(508, "MciAvoUp");
    }
}
