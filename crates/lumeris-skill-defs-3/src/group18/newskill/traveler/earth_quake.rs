//! EarthQuake: Traveler skill that sends rings of earth magic outward from the caster, one ring per tick.
//! Registered ids: 23005.

use lumeris_db::data::gd;
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::get_round_area_actors;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor on the caster's cell (not stackable) and starts the ring ticker: the tick arg is a copy with
/// skill `get_skill(23006, 1)` (when that row is missing the client gets skill id 0; intentional), the caster's cell
/// and `d_actor = 0xFFFFFFFF` (floor packet); due 0, period 350 ms. RNG: none.
// any caster works, PC or not; the copy has its own empty target list, so the cast arg's list is never cleared
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let mut skill = arg.partial_clone();
    skill.affected_actors.clear();
    skill.skill = gd().skills.get_skill(23006, 1);
    let centre = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
    (skill.x, skill.y) = centre;
    skill.d_actor = 0xFFFF_FFFF;
    let st = Quake { s, actor, map_id, skill, centre, count: 0 };
    Ticker::new("EarthQuake", st, tick).start(w, 0, 350);
}

struct Quake {
    s: ActorKey,
    actor: ActorKey,
    map_id: u32,
    skill: SkillArg,
    centre: (u8, u8),
    count: i32,
}

/// Rings 0..14, one per tick: every cell with `(count-1)² < j²+k² <= count²` and `(j+k) % 2 == 0` (j outer, k inner)
/// gets `magic_attack_6(valid targets within 300, Earth, 1)` and a SKILL from the skill actor; at 15 the task ends and
/// the actor is deleted.
/// RNG: per cell [magic attack draws].
fn tick(w: &mut World, st: &mut Quake, me: TaskId) -> HResult {
    let c = st.count;
    if c >= 15 {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    let Some(info) = w.maps.get(&st.map_id).map(|m| m.info) else {
        // the map is gone: end the task instead of retrying the same ring forever
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    };
    for j in -c..=c {
        for k in -c..=c {
            let d2 = j * j + k * k;
            if !(d2 <= c * c && d2 > (c - 1) * (c - 1) && (j + k) % 2 == 0) {
                continue;
            }
            let mut s = st.skill.partial_clone();
            // `cast_u8` wraps a cell off the map edge to a cell where nobody is found
            s.x = cast_u8(i32::from(st.centre.0) + j);
            s.y = cast_u8(i32::from(st.centre.1) + k);
            let (px, py) = (pos_x8to16(s.x, info.width), pos_y8to16(s.y, info.height));
            let list: Vec<_> = get_round_area_actors(w, st.map_id, px, py, 300, false)
                .into_iter()
                .filter(|&i| check_valid_attack_target(w, st.s, i))
                .collect();
            s.affected_actors.clear();
            magic_attack_6(w, st.s, &list, &mut s, Element::Earth, 1.0);
            ground::send_skill(w, st.actor, &s, false);
        }
    }
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    /// The ring cell counts (0,0,8,4,12,12,24,8,32,28,32,24,40,36,44).
    #[test]
    fn earth_quake_ring_cells() {
        let n: Vec<usize> = (0..15i32)
            .map(|c| {
                (-c..=c)
                    .flat_map(|j| (-c..=c).map(move |k| (j, k)))
                    .filter(|&(j, k)| {
                        let d2 = j * j + k * k;
                        d2 <= c * c && d2 > (c - 1) * (c - 1) && (j + k) % 2 == 0
                    })
                    .count()
            })
            .collect();
        assert_eq!(n, [0, 0, 8, 4, 12, 12, 24, 8, 32, 28, 32, 24, 40, 36, 44]);
    }

    /// A mob caster: the PC (one cell away) is hit from ring 2 on; the actor is deleted at the 16th tick.
    #[tokio::test(start_paused = true)]
    async fn earth_quake_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        let n0 = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len());
        proc_only(&mut fx, 23005, mob, pc, 1);
        fx.t.advance(350 * 2 + 1).await;
        let t = fx.trace();
        assert!(t.iter().any(|x| matches!(x, Tr::Magic { element: 4, .. })), "{t:?}");
        fx.t.advance(350 * 14).await;
        assert_eq!(fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len()), n0);
    }

    /// A mob caster that leaves the map mid-cast still runs every ring without touching the cast arg's list, and the skill actor is deleted at the 16th tick.
    #[tokio::test(start_paused = true)]
    async fn earth_quake_edge_mob_caster_own_list_and_end() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        let n0 = fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len());
        let mut a = arg(&fx, 23005, mob, pc, 1);
        a.affected_actors = vec![pc];
        fx.t.step(|w| proc(w, mob, pc, &mut a, 1));
        fx.t.advance(350 * 2 + 1).await;
        assert_eq!(a.affected_actors, [pc]);
        lumeris_map_core::world::actors::delete_actor(fx.w(), mob);
        fx.t.advance(350 * 14).await;
        assert_eq!(fx.t.w.maps.get(&lumeris_map_core::testkit::FIXTURE_MAP).map(|m| m.actors_by_id.len()), n0.map(|n| n - 1));
    }
}
