//! Force Master skill 3395: Force Wave, a placement on the target that deals neutral area magic every 500 ms.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::ids::TaskId;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use super::force_master::{place, skill_in_range};

const COUNTS: [i32; 6] = [0, 4, 7, 8, 10, 15];

/// Another skill placement within 200 of `d` → -17.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let Some((_, x, y)) = d.and_then(|d| pos(w, d)) else { return 0 };
    if skill_in_range(w, s, x, y, 200) { -17 } else { 0 }
}

/// A placement at `d` and a ticker due 0, period 500 ms, `{0,4,7,8,10,15}[lv]` hits of `1.54 + 0.16 * lv` (f32).
/// RNG: none here (see [`tick`]).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the level is checked before anything is placed, so a level above 5 places nothing and cannot leave a stray
    // placement on the map
    let Some(&count_max) = COUNTS.get(usize::from(lv)) else { return };
    let Some((map_id, x, y)) = pos(w, d) else { return };
    let Some(placement) = place(w, s, arg, map_id, x, y) else { return };
    let st = Wave { s, d, placement, arg: arg.partial_clone(), count: 0, count_max, factor: 1.54f32 + 0.16 * f32::from(lv) };
    Ticker::new("Activator", st, tick).start(w, 0, 500);
}

struct Wave {
    s: ActorKey,
    d: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    count: i32,
    count_max: i32,
    factor: f32,
}

/// While hits remain: the valid attack targets of `area(d, 100, true)` (around the target as it moves) go into the
/// arg, neutral magic hits them and the skill packet comes from the placement; then deactivate and delete.
/// RNG: per tick the `magic_attack_6` draws per target.
fn tick(w: &mut World, st: &mut Wave, me: TaskId) -> HResult {
    if st.count < st.count_max {
        let list = area::targets(w, st.s, st.d, 100, true);
        st.arg.affected_actors.clear();
        st.arg.affected_actors.extend(&list);
        magic_attack_6(w, st.s, &list, &mut st.arg, Element::Neutral, st.factor);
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

    /// lv 1 PC→mob: a placement at the mob, 4 Neutral hits of 1.7 (0, 500, 1000, 1500 ms), deleted at 2000 ms.
    #[tokio::test(start_paused = true)]
    async fn force_wave_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(MAG.repeat(4));
        assert_eq!(cast(&mut fx, 3395, 1, pc, mob), 0);
        let [p] = placed(&fx)[..] else { panic!("one placement") };
        assert_eq!(fx.t.w.actor(p).map(|a| (a.x, a.y)).ok(), fx.t.w.actor(mob).map(|a| (a.x, a.y)).ok());
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        fx.t.advance(1600).await;
        let hits = fx.trace().iter().filter(|t| matches!(t, Tr::Magic { n: 1, k, .. } if *k == 1.54 + 0.16)).count();
        assert_eq!(hits, 4);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)].repeat(4));
        fx.t.advance(500).await;
        assert!(placed(&fx).is_empty());
        assert!(fx.trace().iter().all(|t| !matches!(t, Tr::Magic { .. })));
        fx.check_clean("3395");
    }

    /// A second cast onto the placement is refused.
    #[tokio::test(start_paused = true)]
    async fn force_wave_try_cast_blocked_by_placement() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.rng_test.strict = false;
        assert_eq!(tc(&mut fx, 3395, 1, pc, mob), 0);
        cast(&mut fx, 3395, 1, pc, mob);
        assert_eq!(tc(&mut fx, 3395, 1, pc, mob), -17);
    }
}
