//! HPRecoverUP: a passive HP recovery bonus.
//! Registered ids: 103.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

const FIELDS: [(&str, Field); 1] = [("HPRecover", |s| &mut s.hp_recover_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive "HPRecoverUP". RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "HPRecoverUP", true, start, end);
}

/// `hp_recover_skill += lv`.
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

    /// lv 4 → hp_recover_skill +4.
    #[test]
    fn hp_recover_up_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 103, pc, pc, 4);
        passive_round_trip(&mut fx, "HPRecoverUP", |s| s.hp_recover_skill, 4);
    }
}
