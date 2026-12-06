//! Scout skill WalkAround: steps behind the target and may stiffen it.
//! Registered ids: 2133.

use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::geom::get_t_pos;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::prelude::*;


/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Moves the caster to the cell behind d (MoveType::QUICKEN, speed 20000), then `can_addition_apply_default(Stiff,
/// 50)` → `stiff(d, 3000)`. RNG: one `can_addition_apply_default` draw in `0..=99` (none on a boss).
// intentional: the facing passed is the 0..7 index (`ddir / 45`), not degrees; the client shows it that way
// security: the cell behind d is checked first (it can wrap 0 -> 255 at the map edge); an off-map or unwalkable cell
// does not move the caster, so the skill cannot put anyone inside a wall. The stiff roll still happens.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let Some((dx, dy, ddir)) = w.resolve(d).map(|a| (a.actor.x, a.actor.y, a.actor.dir)) else { return };
    let (x, y) = get_t_pos(info, dx, dy, ddir, false);
    if info.walkable_at(x, y).is_some_and(|c| c != 0) {
        let pos = [pos_x8to16(x, info.width), pos_y8to16(y, info.height), 0];
        move_actor(w, MoveKind::Start, s, pos, ddir / 45, 20000, true, MoveType::QUICKEN);
    }
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stiff, 50) {
        let b = stiff(w, arg.skill.clone(), d, 3000);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::MOB_POS;

    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// The mob faces south (dir 0): the caster moves to the cell behind it; draw 49 < 50 stiffens it.
    #[test]
    fn walk_around_trace() {
        let mut fx = SkillFixture::new();
        fx.script([49]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2133, pc, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Stiff".into(), target: mob, life: 3000 }]);
        let p = fx.t.w.actor(pc).map(|a| (a.x, a.y)).expect("pc");
        assert_eq!(p.0, MOB_POS.0);
        assert_ne!(p.1, MOB_POS.1);
        fx.check_clean("2133");
    }

    /// The facing is the 0..7 index, not degrees: d facing 270 leaves the caster at dir 6.
    #[test]
    fn walk_around_facing_index() {
        let mut fx = SkillFixture::new();
        fx.script([50]);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(mob).expect("mob").dir = 270;
        proc_only(&mut fx, 2133, pc, mob, 1);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.dir).ok(), Some(6));
    }

    #[test]
    fn walk_around_roll_fails() {
        let mut fx = SkillFixture::new();
        fx.script([50]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2133, pc, mob, 1);
        fx.rng_args();
        assert!(fx.trace().is_empty());
    }

    /// A wall behind d does not move the caster; the stiff roll still happens.
    #[test]
    fn walk_around_wall_rejected() {
        let mut fx = SkillFixture::new();
        fx.script([49]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (map_id, before) = fx.t.w.actor(pc).map(|a| (a.map_id, (a.x, a.y))).expect("pc");
        let (dx, dy, ddir) = fx.t.w.actor(mob).map(|a| (a.x, a.y, a.dir)).expect("mob");
        let map = fx.t.w.maps.get_mut(&map_id).expect("map");
        let (x, y) = get_t_pos(map.info, dx, dy, ddir, false);
        let mut info = map.info.clone();
        let mut cells = info.walkable.to_vec();
        cells[usize::from(info.width) * usize::from(y) + usize::from(x)] = 0;
        info.walkable = cells.into();
        map.info = Box::leak(Box::new(info));
        proc_only(&mut fx, 2133, pc, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)).expect("pc"), before);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Stiff".into(), target: mob, life: 3000 }]);
    }
}
