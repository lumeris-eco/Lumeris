//! Soul Taker skill 3392: Chasm, a ground placement that pulls targets in and deals dark magic periodically.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete::is_boss};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::{place, skill_in_range};

const COUNTS: [i32; 6] = [0, 5, 5, 7, 8, 9];
const LIFETIME: [i32; 6] = [0, 4600, 4600, 5000, 5700, 6400];
// intentional: lv 2 hits at 4.5, harder than lv 3; the skill data has it that way
const FACTOR: [f32; 6] = [0.0, 1.0, 4.5, 2.0, 2.5, 3.0];

/// -30 under "Chasm"; another placement within 200 of the cell → -17.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Chasm") {
        return -30;
    }
    let Some((x, y)) = area::ground(w, s, arg) else { return 0 };
    if skill_in_range(w, s, x, y, 200) { -17 } else { 0 }
}

/// A placement at the cast cell and a ticker due 0, period `{0,4600,4600,5000,5700,6400}[lv] / {0,5,5,7,8,9}[lv]`
/// ms, that many ticks of dark magic `{0,1,4.5,2,2.5,3}[lv]`. RNG: none here (see [`tick`]).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the level is checked before anything is placed, so a level above 5 places nothing and cannot leave a stray
    // placement on the map
    let l = usize::from(lv);
    let (Some(&count_max), Some(&life), Some(&factor)) = (COUNTS.get(l), LIFETIME.get(l), FACTOR.get(l)) else {
        return;
    };
    if count_max == 0 {
        return;
    }
    let (Some((x, y)), Some((map_id, _, _))) = (area::ground(w, s, arg), pos(w, s)) else { return };
    let Some(placement) = place(w, s, arg, map_id, x, y) else { return };
    let st = Pit { s, placement, arg: arg.partial_clone(), count: 0, count_max, factor };
    Ticker::new("Activator", st, tick).start(w, 0, life / count_max);
}

struct Pit {
    s: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    count: i32,
    count_max: i32,
    factor: f32,
}

/// While ticks remain, every valid attack target of `area(placement, 200, false)` is hit and (non-boss) moved onto
/// the placement (`QUICKEN`, speed 20000); dark magic; the skill packet comes from the placement; then deactivate
/// and delete. RNG: per tick the `magic_attack_6` draws per target.
fn tick(w: &mut World, st: &mut Pit, me: TaskId) -> HResult {
    if st.count < st.count_max {
        let Some((_, x, y)) = pos(w, st.placement) else {
            w.deactivate_task(me);
            return Ok(());
        };
        let list = area::targets(w, st.s, st.placement, 200, false);
        st.arg.affected_actors.clear();
        for &i in &list {
            if !is_boss(w, i) {
                let dir = w.resolve(i).map_or(0, |a| a.actor.dir);
                move_actor(w, MoveKind::Start, i, [x, y, 0], dir, 20000, true, MoveType::QUICKEN);
            }
        }
        magic_attack_6(w, st.s, &list, &mut st.arg, Element::Dark, st.factor);
        ground::send_skill(w, st.placement, &st.arg, false);
        st.count += 1;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 1 at the PC cell: 5 ticks of 920 ms; the first (0 ms) pulls the mob onto the placement and hits Dark 1.
    #[tokio::test(start_paused = true)]
    async fn chasm_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = with_level(&fx, 3392, 1, pc, mob);
        (arg.x, arg.y) = (228, 27); // the PC cell; the mob is 100 away
        // a moving mob needs mob data (non-boss)
        if let Some(m) = fx.t.w.actor_mut(mob).ok().and_then(|a| a.as_mob_mut()) {
            m.base_data = Some(std::sync::Arc::new(lumeris_db::mob::MobData {
                mob_type: lumeris_db::mob::MobType::ANIMAL,
                ..Default::default()
            }));
        }
        fx.script(MAG);
        assert_eq!(cast_arg(&mut fx, 3392, 1, pc, mob, &mut arg), 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        let [p] = placed(&fx)[..] else { panic!("one placement") };
        fx.t.advance(1).await;
        assert!(fx.trace().contains(&Tr::Magic { n: 1, element: Element::Dark as u8, k: 1.0 }));
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        let at = |k| fx.t.w.actor(k).map(|a| (a.x, a.y)).ok();
        assert_eq!(at(mob), at(p));
        fx.t.w.rng_test.strict = false;
        fx.t.advance(4 * 920).await;
        assert_eq!(placed(&fx).len(), 1);
        fx.t.advance(920).await;
        assert!(placed(&fx).is_empty());
    }
}
