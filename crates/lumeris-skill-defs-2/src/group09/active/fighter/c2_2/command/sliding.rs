//! Command skill 2283: a quick slide to the cast cell.
//! Registered ids: 2283.

use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;


/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Dashes to the cast cell (`MoveKind::Start`, speed 20000, `MoveType::QUICKEN`, also sent to the caster). RNG: none.
// security: only a walkable cell on the map is accepted; an off-map or wall cell does nothing, so the client cannot
// move the caster to an arbitrary cell.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let (Some((x, y)), Some(dir)) = (area::walk_cell(w, s, arg), w.resolve(s).map(|a| a.actor.dir)) else { return };
    move_actor(w, MoveKind::Start, s, [x, y, 0], dir, 20000, true, MoveType::QUICKEN);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::kit::area;

    #[test]
    fn sliding_moves_to_the_cast_cell() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2283, 1, pc, mob);
        (arg.x, arg.y) = (3, 4);
        let to = area::ground(&fx.t.w, pc, &arg);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).ok().map(|a| (a.x, a.y)), to);
    }

    /// A wall cell does not move the caster.
    #[test]
    fn sliding_wall_rejected() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fx.wall(3, 4);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2283, 1, pc, mob);
        (arg.x, arg.y) = (3, 4);
        let before = fx.t.w.actor(pc).ok().map(|a| (a.x, a.y));
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.t.w.actor(pc).ok().map(|a| (a.x, a.y)), before);
    }
}
