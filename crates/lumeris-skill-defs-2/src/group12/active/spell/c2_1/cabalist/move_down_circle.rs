//! Cabalist skill 3274: Move Down Circle, a slow on every target around the cast cell.
//! Registered ids: 3274.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid target in the ±150 box around the cast cell (a bare point, no skill actor is placed) gets
/// `move_speed_down` for `3000 * lv` ms, no resist roll. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let life = 3000 * i32::from(lv);
    for act in area::targets_xy(w, s, x, y, 150) {
        let b = concrete::move_speed_down(w, arg.skill.clone(), act, life);
        additions::apply(w, act, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn move_down_circle_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3274, 2, pc, Some(mob)), 0);
        fx.script([]);
        run_at(&mut fx, 3274, 2, pc, mob, mob);
        assert!(fx.rng_args().is_empty());
        assert_eq!(core(&mut fx), [apply("MoveSpeedDown", mob, 6000)]);
    }
}
