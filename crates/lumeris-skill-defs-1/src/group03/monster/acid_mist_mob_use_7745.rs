//! Monster skill Acid Mist (mob use): an earth damage field on the ground cell.
//! Registered ids: 7745.

use lumeris_map_core::combat::damage::element::field_cell;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use super::mob_doughnut_fire_wall_7607::clone_arg;

/// State of the acid mist ticker.
struct Activator {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    factor: f32,
    times: i32,
    count: i32,
    lifetime: i32,
}

/// The ground cell in 16-bit units, the map id and `(width, height)` of the caster's map.
fn ground_of(w: &World, s: ActorKey, arg: &SkillArg) -> Option<(u32, i16, i16, u16, u16)> {
    let map_id = w.resolve(s)?.actor.map_id;
    let info = w.maps.get(&map_id)?.info;
    let (x, y) = area::ground(w, s, arg)?;
    Some((map_id, x, y, info.width, info.height))
}

/// Pre-cast check: -17 when a skill placement is within 100 of the ground cell, -6 off the map, 0 on an earth tile,
/// else -12. RNG: none.
pub fn before_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg, _lv: u8) {
    let Some((map_id, x, y, width, height)) = ground_of(w, s, arg) else { return };
    let earth = field_cell(w, map_id, arg.x, arg.y, Element::Earth);
    arg.result = if check_actor_skill_in_range(w, map_id, x, y, 100) {
        -17
    } else if u16::from(arg.x) >= width || u16::from(arg.y) >= height {
        -6
    } else if earth.unwrap_or(0) > 0 {
        0
    } else {
        -12
    };
}

/// Repeats the range and bounds checks (silent return, no earth check), places a skill actor at the ground cell,
/// then starts the ticker (due 0, period 500). RNG: none here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the placement uses the caster's map, so a missing target cannot stop or crash the skill
    let Some((map_id, x, y, width, height)) = ground_of(w, s, arg) else { return };
    if check_actor_skill_in_range(w, map_id, x, y, 100) || u16::from(arg.x) >= width || u16::from(arg.y) >= height {
        return;
    }
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let factor = 1.5f32 + 0.1f32 * f32::from(lv);
    let lv = i32::from(lv);
    let st = Activator { s, actor, arg: clone_arg(arg), factor, times: 30 - 5 * lv, count: 0, lifetime: 35000 - 5000 * lv };
    Ticker::new("Activator", st, tick).start(w, 0, 500);
}

/// While `count <= times && lifetime > 0`: clear `affected_actors`, Earth `magic_attack_6`, factor `factor`, on the
/// valid targets within 100 of the actor, SKILL from the actor; else deactivate and delete. `lifetime -= 500` every
/// tick. RNG: the magic attack draws per damage tick.
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    if w.resolve(st.actor).is_none() {
        w.deactivate_task(me);
        return Ok(());
    }
    if st.count <= st.times && st.lifetime > 0 {
        st.arg.affected_actors.clear();
        let list = area::targets(w, st.s, st.actor, 100, false);
        magic_attack_6(w, st.s, &list, &mut st.arg, Element::Earth, st.factor);
        ground::send_skill(w, st.actor, &st.arg, false);
        st.count += 1;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    st.lifetime -= 500;
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;
    use crate::group03::monster::mob_doughnut_fire_wall_7607::tests::placements;

    fn earth_at_pc(fx: &SkillFixture) -> u8 {
        let map_id = fx.t.w.actor(fx.pc).map_or(0, |a| a.map_id);
        fx.t.w.maps.get(&map_id).and_then(|m| m.info.elements[Element::Earth].get(m.info.width, PC_CELL.0, PC_CELL.1)).unwrap_or(0)
    }

    /// lv 5 on the PC's cell: times 5, lifetime 10000: 6 damage ticks on PC and partner (the caster is no target),
    /// deleted on the 7th tick.
    #[tokio::test(start_paused = true)]
    async fn acid_mist_mob_use_lv5_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG; 12]);
        let mut arg = fx.arg(7745, 5, mob, pc);
        (arg.x, arg.y) = PC_CELL;
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 5));
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        fx.t.advance(0).await;
        fx.t.advance(2_500).await;
        assert_eq!(fx.rng_args(), [(0, 0); 12]);
        let tick = vec![Tr::Area { center: PC_POS, r: 100, n: 3 }, Tr::Magic { n: 2, element: Element::Earth as u8, k: 1.5f32 + 0.1f32 * 5.0 }, Tr::Remove {
            name: "Relement".into(),
        }];
        assert_eq!(fx.trace(), (0..6).flat_map(|_| tick.clone()).collect::<Vec<_>>());
        assert_eq!(placements(&fx), 1);
        fx.t.advance(500).await;
        assert_eq!(placements(&fx), 0);
        fx.check_clean("7745");
    }

    /// lv 7: times -5, so the first tick deletes the placement without damage.
    #[tokio::test(start_paused = true)]
    async fn acid_mist_mob_use_lv7_no_tick() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        let mut arg = fx.arg(7745, 7, mob, pc);
        (arg.x, arg.y) = PC_CELL;
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 7));
        fx.t.advance(0).await;
        assert!(fx.rng_args().is_empty());
        assert_eq!(placements(&fx), 0);
    }

    /// A gone target still places on the caster's map.
    #[test]
    fn acid_mist_mob_use_gone_target_uses_caster_map() {
        let mut fx = SkillFixture::new();
        let (mob, partner) = (fx.mob, fx.partner);
        ground::remove(&mut fx.t.w, partner);
        fx.script([]);
        let mut arg = fx.arg(7745, 1, mob, partner);
        (arg.x, arg.y) = PC_CELL;
        fx.t.step(|w| proc(w, mob, partner, &mut arg, 1));
        assert_eq!(placements(&fx), 1);
    }

    /// `before_cast`: earth tile → 0 else -12; a placement in range → -17; off the map → -6 (`proc` then places
    /// nothing).
    #[test]
    fn acid_mist_mob_use_before_cast_results() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let want = if earth_at_pc(&fx) > 0 { 0 } else { -12 };
        let mut arg = fx.arg(7745, 1, mob, pc);
        (arg.x, arg.y) = PC_CELL;
        before_cast(&mut fx.t.w, mob, Some(pc), &mut arg, 1);
        assert_eq!(arg.result, want);
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 1));
        assert_eq!(placements(&fx), 1);
        before_cast(&mut fx.t.w, mob, Some(pc), &mut arg, 1);
        assert_eq!(arg.result, -17);
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 1));
        assert_eq!(placements(&fx), 1, "Proc repeats the range check");
        let mut off = fx.arg(7745, 1, mob, pc);
        (off.x, off.y) = (255, 255);
        before_cast(&mut fx.t.w, mob, Some(pc), &mut off, 1);
        let width = fx.t.w.maps.values().next().map_or(0, |m| m.info.width);
        if width < 256 {
            assert_eq!(off.result, -6);
        }
    }
}
