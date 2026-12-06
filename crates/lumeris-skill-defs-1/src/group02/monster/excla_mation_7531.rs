//! Monster skill Exclamation: may confuse everyone around the caster, then a physical hit.
//! Registered ids: 7531.

use lumeris_map_core::combat::additions::concrete::confuse;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::phalanx_7529::area_strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `area_strike` with radius 300 and `Confuse`. RNG: one status roll per target, then the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    area_strike(w, s, arg, 300, DefaultAdditions::Confuse, confuse);
}

#[cfg(test)]
mod tests {
    #[test]
    fn excla_mation_trace() {
        crate::group02::monster::phalanx_7529::tests::area_strike_case(7531, "Confuse");
    }
}
