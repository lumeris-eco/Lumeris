//! Tatarabe skill 905: Go Ri Ki, a passive that holds its level value for other code to read.

use crate::group15::passive::advance_novice::joker::full_weapon_master::passive;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive `"GoRiKi"`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, s, arg, "GoRiKi", Some(start), Some(end));
}

/// Stores `GoRiKi = 10 * lv`; the status calculation reads it as the percent bonus on max payload.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let l = i32::try_from(lv_index(c)).unwrap_or(0);
    c.set_var("GoRiKi", 10 * l);
}

/// Sets `GoRiKi` to 0.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("GoRiKi", 0);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 4: the passive holds `GoRiKi`; its end leaves 0.
    #[test]
    fn go_ri_ki_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 905, 4, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "GoRiKi".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, pc, "GoRiKi", "GoRiKi"), Some(40));
        fx.check_clean("905");
    }

    #[test]
    fn go_ri_ki_end_value() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut c = lumeris_map_core::combat::additions::AdditionCore::new(
            "GoRiKi",
            lumeris_map_core::combat::additions::BaseKind::Passive,
            fx.arg(905, 4, pc, pc).skill,
            0,
            0,
        );
        c.skill = Some(lumeris_db::skill::Skill { level: 4, ..Default::default() });
        end(fx.w(), pc, &mut c);
        assert_eq!(c.var("GoRiKi"), 0);
    }
}
