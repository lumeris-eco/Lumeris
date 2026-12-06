//! Dark Stalker skill 2277: an eclipse on the cast cell that clears the holy field element for a while.
//! Registered ids: 2277.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::element::{field_cell, set_field_element};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// A skill actor within 100 of the cast cell → -17.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return 0 };
    let Some((x, y)) = area::ground(w, s, arg) else { return 0 };
    if check_actor_skill_in_range(w, map_id, x, y, 100) { -17 } else { 0 }
}

struct Eclipse {
    actor: ActorKey,
    lifetime: i32,
    map_id: u32,
    center: (u8, u8),
    times: u32,
    /// The holy cell values as found on the first tick.
    saved: Vec<(u8, u8, u8)>,
}

/// Places a visible, non-stackable skill actor on the cast cell (`HandlerKind::Null`) and starts a ticker (first tick
/// at once, then every 1000 ms) that runs for `25000+5000*lv` ms and then removes it. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(skill), Some(map_id), Some((x, y))) =
        (arg.skill.clone(), w.resolve(d).map(|a| a.actor.map_id), area::ground(w, s, arg))
    else {
        return;
    };
    let Some(actor) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 1500) else { return };
    let st = Eclipse { actor, lifetime: 25000 + 5000 * i32::from(lv), map_id, center: (arg.x, arg.y), times: 0, saved: Vec::new() };
    Ticker::new("CancelLightCircle", st, tick).start(w, 0, 1000);
}

/// The first tick saves the holy cells and zeroes them; the last restores the saved values.
// intentional: the bound `x < cx + 1` covers only the 2×2 cells x-1..x, y-1..y, and at x (or y) 0 the u8 start wraps
// to 255 so nothing is cleared.
fn tick(w: &mut World, st: &mut Eclipse, me: TaskId) -> HResult {
    if st.lifetime > 0 {
        if st.times == 0 {
            let (cx, cy) = st.center;
            for x in (cx.wrapping_sub(1)..cx.saturating_add(1)).filter(|_| cx > 0) {
                for y in (cy.wrapping_sub(1)..cy.saturating_add(1)).filter(|_| cy > 0) {
                    // a cell off the map is skipped
                    if let Some(v) = field_cell(w, st.map_id, x, y, Element::Holy) {
                        st.saved.push((x, y, v));
                        set_field_element(w, st.map_id, x, y, Element::Holy, 0);
                    }
                }
            }
        }
        st.times += 1;
        st.lifetime -= 1000;
    } else {
        for &(x, y, v) in &st.saved {
            set_field_element(w, st.map_id, x, y, Element::Holy, v);
        }
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 1: the holy cells (5, 5)'s 2×2 square are zeroed on the first tick and restored when the eclipse actor goes
    /// after 30 s (31 ticks); a second cast on it is refused (-17).
    #[tokio::test(start_paused = true)]
    async fn cancel_light_circle_lv1_lifetime_two_by_two() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let mut arg = fx.arg(2277, 1, pc, pc);
        arg.skill = Some(sk(2277, 1));
        (arg.x, arg.y) = (5, 5);
        let map = fx.t.w.actor(pc).map(|a| a.map_id).unwrap_or_default();
        let holy = |fx: &SkillFixture, x, y| super::field_cell(&fx.t.w, map, x, y, Element::Holy);
        for (x, y) in [(4, 4), (5, 5), (6, 6)] {
            super::set_field_element(&mut fx.t.w, map, x, y, Element::Holy, 9);
        }
        fx.t.step(|w| super::proc(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Task { name: "CancelLightCircle".into(), due: 0 }]);
        fx.t.advance(1).await;
        // only the 2×2 cells x-1..x, y-1..y are cleared, (6, 6) is not
        assert_eq!((holy(&fx, 4, 4), holy(&fx, 5, 5), holy(&fx, 6, 6)), (Some(0), Some(0), Some(9)));
        assert_eq!(fx.t.step(|w| super::try_cast(w, pc, None, &mut arg)), -17);
        fx.t.advance(31_000).await;
        assert_eq!(fx.t.step(|w| super::try_cast(w, pc, None, &mut arg)), 0);
        assert_eq!((holy(&fx, 4, 4), holy(&fx, 5, 5)), (Some(9), Some(9)));
        assert!(fx.rng_args().is_empty());
    }
}
