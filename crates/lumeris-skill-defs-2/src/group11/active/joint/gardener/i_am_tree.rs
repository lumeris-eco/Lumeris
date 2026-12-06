//! Gardener skill 2453: I Am Tree, the target takes the look of a small tree.
//! Registered ids: 2453.

use lumeris_db::data::gd;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Mob id of the small tree (小樹) whose picture the target takes.
const TREE_MOB: u32 = 30040003;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the default buff "IAmTree" on `d` for `i32::MAX` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "IAmTree", i32::MAX, i32::MAX, beh));
}

/// Gives the target the look of mob 30040003.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    // security: a missing mob row leaves the PC's look unchanged instead of failing
    if let Some(m) = gd().mobs.mob(TREE_MOB) {
        trance(w, a, m.pictid);
    }
}

/// Resets the look (`trance_id` 0).
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    trance(w, a, 0);
}

/// A PC gets `trance_id = pict` and, when online, a char-info-update broadcast.
fn trance(w: &mut World, a: ActorKey, pict: u32) {
    let Ok(pc) = w.pc_mut(a) else { return };
    pc.trance_id = pict;
    if pc.online {
        broadcast(w, EventType::CharInfoUpdate, None, a, true);
    }
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// The buff is (nearly) permanent; removing it resets `trance_id`.
    #[test]
    fn i_am_tree_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2453, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "IAmTree".into(), target: pc, life: i32::MAX }]);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.trance_id = 5;
        }
        fx.t.step(|w| additions::remove(w, pc, "IAmTree"));
        assert_eq!(fx.t.w.pc(pc).map(|p| p.trance_id), Ok(0));
    }
}
