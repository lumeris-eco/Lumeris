//! PassiveVit: passive +20 VIT.
//! Registered ids: 25003.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::passive_str::{add, apply_passive};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the passive "PassiveVit" on d. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, d, arg, "PassiveVit", start, end);
}

/// +20 VIT.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.vit_skill, 20);
}

/// -20 VIT.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.vit_skill, -20);
}

#[cfg(test)]
mod tests {
    #[test]
    fn passive_vit_trace() {
        crate::sunflower::passive_str::tests::passive_case(25003, "PassiveVit", |s| s.vit_skill);
    }
}
