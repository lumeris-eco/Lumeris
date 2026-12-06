//! PassiveInt: passive +20 INT.
//! Registered ids: 25002.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::passive_str::{add, apply_passive};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the passive "PassiveInt" on d. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, d, arg, "PassiveInt", start, end);
}

/// +20 INT.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.int_skill, 20);
}

/// -20 INT.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, |s| &mut s.int_skill, -20);
}

#[cfg(test)]
mod tests {
    #[test]
    fn passive_int_trace() {
        crate::sunflower::passive_str::tests::passive_case(25002, "PassiveInt", |s| s.int_skill);
    }
}
