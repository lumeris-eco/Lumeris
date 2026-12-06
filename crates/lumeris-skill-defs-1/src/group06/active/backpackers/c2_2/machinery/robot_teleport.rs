//! Machinery skill 2325: Robot Teleport, moves the caster to a chosen cell while a robot pet is out.
//! Registered ids: 2325.

use lumeris_map_core::combat::skill_util::get_pet;
use lumeris_map_core::social::chat::send_system_text;
use lumeris_map_core::world::movement::teleport_actor;
use lumeris_skill::kit::area::walk_cell;
use lumeris_skill::prelude::*;

use super::robot_amobm::robot;

/// Castable only with a robot pet out; otherwise -54.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if robot(w, s) { 0 } else { -54 }
}

/// The pet is checked again (gone → system message); with a robot the caster teleports to the target cell.
/// RNG: none.
// security: only a walkable cell on the map moves the caster; walls and off-map cells are refused, so the skill
// never puts anyone inside a wall or off the map
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if get_pet(w, s).is_none() {
        // a non-PC or offline caster has no session: the message is only sent where there is one
        if let Some(sid) = w.session_of(s) {
            send_system_text(w, sid, "Current equipment cannot use this skill");
        }
        return;
    }
    if robot(w, s)
        && let Some((x, y)) = walk_cell(w, s, arg)
    {
        teleport_actor(w, s, x, y);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// Cell (120, 110) → 16-bit position of the cell centre.
    #[test]
    fn robot_teleport_trace() {
        let mut fx = SkillFixture::new();
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        fx.script([]);
        let (pc, e) = (fx.pc, entry(2325));
        let mut arg = fx.arg(2325, 1, pc, pc);
        (arg.x, arg.y) = (120, 110);
        assert_eq!(try_cast(&mut fx.t.w, pc, Some(pc), &mut arg), 0);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        let want = (lumeris_db::global::pos_x8to16(120, 256), lumeris_db::global::pos_y8to16(110, 256));
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)), Ok(want));
        assert!(fx.rng_args().is_empty());
    }

    /// security: a wall cell does not teleport the caster.
    #[test]
    fn robot_teleport_wall_rejected() {
        let mut fx = SkillFixture::new();
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        fx.script([]);
        fx.wall(120, 110);
        let (pc, e) = (fx.pc, entry(2325));
        let mut arg = fx.arg(2325, 1, pc, pc);
        (arg.x, arg.y) = (120, 110);
        let before = fx.t.w.actor(pc).map(|a| (a.x, a.y));
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)), before);
    }

    /// No pet: -54, and `proc` only sends the message (no move).
    #[test]
    fn robot_teleport_no_pet() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2325), fx.pc, fx.pc, 1), -54);
        let (pc, e) = (fx.pc, entry(2325));
        let mut arg = fx.arg(2325, 1, pc, pc);
        (arg.x, arg.y) = (120, 110);
        let before = fx.t.w.actor(pc).map(|a| (a.x, a.y));
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)), before);
    }

    /// A non-robot pet: `try_cast` returns -54 (and `proc` does nothing).
    #[test]
    fn robot_teleport_not_robot() {
        let mut fx = SkillFixture::new();
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::pet(&mut fx, lumeris_db::mob::MobType::MACHINE_RIDE);
        fx.script([]);
        assert_eq!(fx.cast(entry(2325), fx.pc, fx.pc, 1), -54);
    }
}
