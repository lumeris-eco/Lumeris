//! MPRecoverUP: a passive MP recovery bonus.
//! Registered ids: 104.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

const FIELDS: [(&str, Field); 1] = [("MPRecover", |s| &mut s.mp_recover_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive "MPRecoverUP". RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "MPRecoverUP", true, start, end);
}

/// `mp_recover_skill += lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = i32::from(level(c));
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
}

/// Takes the bonus back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{passive_round_trip, run};

    /// lv 2 → mp_recover_skill +2.
    #[test]
    fn mp_recover_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 104, pc, pc, 2);
        passive_round_trip(&mut fx, "MPRecoverUP", |s| s.mp_recover_skill, 2);
    }
}
