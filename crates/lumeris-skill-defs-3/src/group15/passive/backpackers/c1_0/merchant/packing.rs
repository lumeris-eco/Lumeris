//! Merchant skill 702: Packing, a passive that holds its level value for other code to read.

use crate::group15::passive::advance_novice::joker::full_weapon_master::passive;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive `"Packing"`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, s, arg, "Packing", Some(start), Some(end));
}

/// Stores `Packing = 10 * lv`; `calc_status` reads it as the percent bonus on equipment volume-up.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let l = i32::try_from(lv_index(c)).unwrap_or(0);
    c.set_var("Packing", 10 * l);
}

/// Writes `Packing = 10 * lv` again (the end handler leaves the value in place).
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let l = i32::try_from(lv_index(c)).unwrap_or(0);
    c.set_var("Packing", 10 * l);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 3: the passive holds `Packing`; its end leaves the value (`end` writes the same `10*lv`).
    #[test]
    fn packing_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 702, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Packing".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, pc, "Packing", "Packing"), Some(30));
        fx.check_clean("702");
    }

    #[test]
    fn packing_end_value() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut c = lumeris_map_core::combat::additions::AdditionCore::new(
            "Packing",
            lumeris_map_core::combat::additions::BaseKind::Passive,
            fx.arg(702, 3, pc, pc).skill,
            0,
            0,
        );
        c.skill = Some(lumeris_db::skill::Skill { level: 3, ..Default::default() });
        end(fx.w(), pc, &mut c);
        assert_eq!(c.var("Packing"), 30);
    }
}
