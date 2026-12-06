//! Acid Mist: a placed earth cloud that deals magic damage every 500 ms; needs an earth tile.
//! Registered ids: 3052.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::element::field_cell;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::social::chat::send_system_text;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// The caster's map id and the cast cell's field element `e` (`None` off the grid).
fn cell(w: &World, s: ActorKey, arg: &SkillArg, e: Element) -> Option<(u32, Option<u8>)> {
    let map_id = w.resolve(s)?.actor.map_id;
    Some((map_id, field_cell(w, map_id, arg.x, arg.y, e)))
}

/// Ground-element cast check: -17 with a blocking placement within 100 of the cast cell, -6 off the map, 0 on a
/// tile of element `e`, else -12. A gone caster gives -6.
pub(crate) fn ground_check(w: &World, s: ActorKey, arg: &SkillArg, e: Element) -> i32 {
    let (Some((map_id, v)), Some((x, y))) = (cell(w, s, arg, e), area::ground(w, s, arg)) else { return -6 };
    if check_actor_skill_in_range(w, map_id, x, y, 100) {
        -17
    } else if v.is_none() {
        -6
    } else if v > Some(0) {
        0
    } else {
        -12
    }
}

/// Ground-element re-check at cast time: a cell whose element `e` is 0 tells a PC "Cannot use at the specified
/// coordinates" and the cast stops. Returns the map id to place on.
pub(crate) fn ground_ok(w: &mut World, s: ActorKey, arg: &SkillArg, e: Element) -> Option<u32> {
    // a cell off the map aborts the cast; a non-PC caster gets no message
    let (map_id, v) = cell(w, s, arg, e)?;
    if v? == 0 {
        if w.pc(s).is_ok()
            && let Some(sid) = w.session_of(s)
        {
            send_system_text(w, sid, "Cannot use at the specified coordinates");
        }
        return None;
    }
    Some(map_id)
}

/// Needs an earth tile at the cast cell (`ground_check`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    ground_check(w, s, arg, Element::Earth)
}

/// State of the Acid Mist ticker.
struct Activator {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    factor: f32,
    times: i32,
    count: i32,
    lifetime: i32,
}

/// Re-checks the earth tile, places an actor at the cast cell and starts the ticker (due 0, period 500 ms). No
/// random draws here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the placement uses the caster's map, so a missing target is harmless
    let Some(map_id) = ground_ok(w, s, arg, Element::Earth) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let factor = 1.5f32 + 0.1f32 * f32::from(lv);
    let lv = i32::from(lv);
    let st = Activator { s, actor, arg: arg.partial_clone(), factor, times: 30 - 5 * lv, count: 0, lifetime: 35000 - 5000 * lv };
    Ticker::new("Activator", st, tick).start(w, 0, 500);
}

/// While `count <= times && lifetime > 0`: clears `affected_actors`, hits the valid attack targets within 100 of the
/// placement with earth magic at `factor`, sends the skill packet from the placement, `count += 1`,
/// `lifetime -= 500`; then the task stops and the placement is removed. Random draws: those of `magic_attack_6`,
/// per tick.
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    if st.count <= st.times && st.lifetime > 0 {
        st.arg.affected_actors.clear();
        let list = area::targets(w, st.s, st.actor, 100, false);
        magic_attack_6(w, st.s, &list, &mut st.arg, Element::Earth, st.factor);
        ground::send_skill(w, st.actor, &st.arg, false);
        st.count += 1;
        st.lifetime -= 500;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 5 at the mob's cell (earth 10): times 5 → 6 damage ticks on the mob, deleted at the 7th.
    #[tokio::test(start_paused = true)]
    async fn acid_mist_lv5_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        set_elem(&mut fx, Element::Earth, 10);
        fx.script([MAG; 6].concat());
        let (r, _) = cast_with(&mut fx, 3052, pc, mob, 5, |a| (a.x, a.y) = (229, 27));
        assert_eq!(r, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        fx.t.advance(0).await;
        fx.t.advance(2_500).await;
        assert_eq!(fx.rng_args().len(), 12);
        let hits = fx.trace().iter().filter(|t| matches!(t, Tr::Area { center, r: 100, .. } if *center == MOB_POS)).count();
        assert_eq!(hits, 6);
        assert_eq!(placements(&fx), 1);
        fx.t.advance(500).await;
        assert_eq!(placements(&fx), 0);
        fx.check_clean("3052");
    }

    /// Cast check: no earth → -12; a placement in range → -17; off the map → -6.
    #[test]
    fn acid_mist_try_cast_results() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        set_elem(&mut fx, Element::Earth, 0);
        assert_eq!(cast_at_pc(&mut fx, 3052, pc, pc, 1).0, -12);
        set_elem(&mut fx, Element::Earth, 1);
        assert_eq!(cast_at_pc(&mut fx, 3052, pc, pc, 1).0, 0);
        assert_eq!(cast_at_pc(&mut fx, 3052, pc, pc, 1).0, -17);
        let mut a = arg(&fx, 3052, 1, pc, pc);
        if let Some(m) = fx.t.w.maps.values_mut().next() {
            let mut info = m.info.clone();
            info.width = 100;
            m.info = Box::leak(Box::new(info));
        }
        (a.x, a.y) = (200, 200);
        assert_eq!(ground_check(&fx.t.w, pc, &a, Element::Earth), -6);
    }

    /// A mob caster on a non-earth cell gets no message and no crash; nothing is placed.
    #[test]
    fn acid_mist_mob_caster_no_earth() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        set_elem(&mut fx, Element::Earth, 0);
        proc_only(&mut fx, 3052, mob, pc, 1);
        assert_eq!(placements(&fx), 0);
    }
}
