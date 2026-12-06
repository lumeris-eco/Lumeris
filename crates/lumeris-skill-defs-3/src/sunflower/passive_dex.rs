//! PassiveDex: passive +20 DEX.
//! Registered ids: 25004.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::passive_str::{add, apply_passive};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the passive "PassiveDex" on d. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, d, arg, "PassiveDex", start, end);
}

/// +20 DEX.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.dex_skill, 20);
}

/// -20 DEX.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.dex_skill, -20);
}

#[cfg(test)]
mod tests {
    #[test]
    fn passive_dex_trace() {
        crate::sunflower::passive_str::tests::passive_case(25004, "PassiveDex", |s| s.dex_skill);
    }
}
