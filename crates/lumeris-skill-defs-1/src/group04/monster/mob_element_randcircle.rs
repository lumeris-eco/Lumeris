//! Monster skills: element random circle, a burst of follow-up casts at random points.
//! Registered ids: 7614, 7615, 7616, 7617, 7618, 7619, 7620, 7621, 7622, 7623, 7695, 7697.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _next_id: u32, _count: i32) -> i32 {
    0
}

/// `count` auto-casts of `next_id` at `lv`, delay 0, without a cell (x/y stay 0xFF). RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, next_id: u32, count: i32) {
    for _ in 0..count {
        arg.auto_cast.push(create_auto_cast_info(next_id, lv, 0, 0xFF, 0xFF));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group04::reg::ROWS;

    #[test]
    fn mob_element_randcircle_trace() {
        let e = ROWS.iter().find(|e| e.id == 7619).unwrap();
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        let mut arg = fx.arg(7619, 2, mob, mob);
        fx.script([]);
        fx.t.step(|w| (e.proc)(w, mob, mob, &mut arg, 2));
        assert!(fx.rng_args().is_empty());
        let got: Vec<_> = arg.auto_cast.iter().map(|i| (i.skill_id, i.level, i.delay, i.x, i.y)).collect();
        assert_eq!(got, [(7674, 2, 0, 0xFF, 0xFF); 3]);
    }
}
