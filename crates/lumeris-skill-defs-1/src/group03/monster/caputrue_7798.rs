//! Monster skill Caputrue: sends a PC target back to its save point.
//! Registered ids: 7798.

use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_map_core::HResult;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::map_change::send_actor_to_map;
use lumeris_skill::kit::Ticker;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC target is sent to its save point; the 8-bit save cell is converted with the **current** map's
/// width/height. RNG: none.
// security: the warp is queued to the next scheduler step with the target computed now, so the SKILL packet and
// the rest of the cast never run on an actor that has already left the map
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let Ok(pc) = w.pc(d) else { return };
    let (map, sx, sy, cur) = (pc.save_map, pc.save_x, pc.save_y, pc.map_id);
    let Some(info) = w.maps.get(&cur).map(|m| m.info) else { return };
    let to = (d, map, pos_x8to16(sx, info.width), pos_y8to16(sy, info.height));
    Ticker::new("Caputrue", to, warp).start(w, 0, 0);
}

fn warp(w: &mut World, &mut (pc, map, x, y): &mut (ActorKey, u32, i16, i16), me: TaskId) -> HResult {
    w.deactivate_task(me);
    send_actor_to_map(w, pc, map, x, y, false);
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// The PC stays put during `proc` and is at its save cell after the next step; a mob target is ignored.
    #[tokio::test(start_paused = true)]
    async fn caputrue_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            (p.save_map, p.save_x, p.save_y) = (FIXTURE_MAP, 10, 10);
        }
        let info = fx.t.w.maps.get(&FIXTURE_MAP).expect("map").info;
        let want = (pos_x8to16(10, info.width), pos_y8to16(10, info.height));
        fx.script([]);
        cast(&mut fx, 7798, mob, pc, 1);
        assert_eq!(fx.trace(), [Tr::Task { name: "Caputrue".into(), due: 0 }]);
        let pos = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.x, a.y)).expect("pc");
        assert_eq!(pos(&fx), PC_POS);
        fx.t.advance(1).await;
        assert_eq!(pos(&fx), want);
        fx.check_clean("7798");
    }

    #[test]
    fn caputrue_mob_target_ignored() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        cast(&mut fx, 7798, pc, mob, 1);
        assert!(fx.trace().is_empty());
    }
}
