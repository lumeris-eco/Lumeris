//! Command skill 2409: two rush hits (2410) followed by two area blasts (2411).
//! Registered ids: 2409.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Queues auto-casts (2410, 0), (2410, 300), (2411, 3000), (2411, 3300) (id, delay ms) at `lv`. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    for (id, delay) in [(2410, 0), (2410, 300), (2411, 3000), (2411, 3300)] {
        arg.auto_cast.push(create_auto_cast_info(id, lv, delay, 0xFF, 0xFF));
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn rush_bom_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2409, 2, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 2));
        assert!(fx.rng_args().is_empty());
        let ac: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect();
        assert_eq!(ac, [(2410, 2, 0), (2410, 2, 300), (2411, 2, 3000), (2411, 2, 3300)]);
    }
}
