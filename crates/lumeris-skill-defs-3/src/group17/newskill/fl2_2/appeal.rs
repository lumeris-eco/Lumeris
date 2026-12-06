//! Appeal: draws the hate of everything near the caster.
//! Registered ids: 2383.

use lumeris_map_core::combat::skill_util::attract_mob;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `attract_mob(s, a, 2500 + 500 * lv)` for every valid target within 200 of the caster; no damage. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    let hate = 2500 + 500 * i32::from(lv);
    for a in area::targets(w, s, s, 200, false) {
        attract_mob(w, s, a, hate);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn appeal_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2383, pc, mob, 1).0, 0);
        // the hate goes through the AI hook (no trace in the fixture)
        assert_eq!(fx.trace(), [Tr::Area { center: (10050, 10050), r: 200, n: 2 }]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2383");
    }
}
