//! Marionest skill 2328: Mario Ctrl, places a controlled puppet mob.
//! Registered ids: 2328.

use lumeris_map_core::combat::additions::{self, Class, concrete::{cannot_move, default_buff}};
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::area::ground;
use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::sum_arcana_card4::MobOwner;

const MOBS: [u32; 6] = [0, 26320000, 26280000, 26290000, 26300000, 26310000];
const LIFETIME: i32 = 25000;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Spawns the puppet mob of the level at the clicked cell (master = caster) and puts the 25 s "MarioCtrl" buff
/// (class "MarioCtrlBuff", its end deletes the mob) on the caster; without "MarioCtrlMove" the caster also gets
/// a 25 s "CannotMove". RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the mob table ends the skill here
    let Some(&mob_id) = MOBS.get(usize::from(lv)) else { return };
    let (Some(map_id), Some((x, y))) = (w.resolve(s).map(|a| a.actor.map_id), ground(w, s, arg)) else { return };
    // the buff is only put on when the spawn succeeded, so its end always has a mob to delete
    if let Some(mob) = spawn_mob(w, map_id, mob_id, x, y, 2500, Some(s)) {
        let mut b = default_buff(arg.skill.clone(), "MarioCtrl", LIFETIME);
        b.class = Class::Custom("MarioCtrlBuff");
        b.beh.push(Box::new(MobOwner { mob }));
        additions::apply(w, s, b);
    }
    if !additions::has(w, s, "MarioCtrlMove") {
        additions::apply(w, s, cannot_move(arg.skill.clone(), LIFETIME));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// The fixture has no mob rows: no puppet, the caster still cannot move for 25 s.
    #[test]
    fn mario_ctrl_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(fx.cast(entry(2328), pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "CannotMove".into(), target: pc, life: LIFETIME }]);
        fx.check_clean("2328");
    }

    /// With "MarioCtrlMove" (Soul Bestowal) the caster keeps moving.
    #[test]
    fn mario_ctrl_with_ctrl_move() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        additions::apply(&mut fx.t.w, pc, default_buff(None, "MarioCtrlMove", 0));
        fx.trace();
        assert_eq!(fx.cast(entry(2328), pc, pc, 1), 0);
        assert_eq!(fx.trace(), []);
    }
}
