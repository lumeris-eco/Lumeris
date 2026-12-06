//! PassiveMag: passive +20 MAG.
//! Registered ids: 25005.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::passive_str::{add, apply_passive};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the passive "PassiveMag" on d. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, d, arg, "PassiveMag", start, end);
}

/// +20 MAG.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.mag_skill, 20);
}

/// -20 MAG.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.mag_skill, -20);
}

#[cfg(test)]
mod tests {
    #[test]
    fn passive_mag_trace() {
        crate::sunflower::passive_str::tests::passive_case(25005, "PassiveMag", |s| s.mag_skill);
    }
}
