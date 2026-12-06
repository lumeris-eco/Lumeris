//! Dark Stalker skill 2406: five chained casts of 2407.
//! Registered ids: 2406.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Queues five auto-casts of 2407 at `lv`, delays 0/560/1120/1680/2240 ms.
/// RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.auto_cast.extend((0..5).map(|i| create_auto_cast_info(2407, lv, 560 * i, 0xFF, 0xFF)));
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn darkness_of_night_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2406, 4, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 4));
        assert!(fx.rng_args().is_empty());
        let ac: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect();
        assert_eq!(ac, [(2407, 4, 0), (2407, 4, 560), (2407, 4, 1120), (2407, 4, 1680), (2407, 4, 2240)]);
    }
}
