//! Elementaler skill 3265: Lava Flow, a placed fire storm that stiffens and hits the targets around it.
//! Registered ids: 3265.

use lumeris_skill::prelude::*;

use super::icicle_tempest::{Storm, place, tree_lv};
use crate::group12::active::spell::c2_1::druid::flash_light::blocked;

const COUNT_MAX: [i32; 6] = [0, 4, 5, 5, 6, 6];
const LIFETIME: [i32; 6] = [0, 4500, 5000, 5500, 6000, 6000];
/// `count_max` by Earth Storm (3049) base level 1..5, then by Lava Flow level 1..5.
const EARTH_STORM: [[i32; 5]; 5] = [[5, 5, 6, 6, 7], [5, 6, 6, 7, 8], [6, 7, 7, 8, 8], [7, 7, 8, 9, 10], [8, 9, 9, 10, 11]];

/// `(factor, count_max, period)` of the storm; `None` outside 1..5.
fn table(w: &World, s: ActorKey, lv: u8) -> Option<(f32, i32, i32)> {
    let i = usize::from(lv);
    let (Some(&base), Some(&life)) = (COUNT_MAX.get(i), LIFETIME.get(i)) else { return None };
    if i == 0 {
        return None;
    }
    let mut factor = 1.0f32;
    if tree_lv(w, s, 3013).iter().any(Option::is_some) {
        factor = [1.2, 1.4, 1.6, 1.8, 2.0][i - 1];
    }
    let mut count_max = base;
    for t in tree_lv(w, s, 3049).into_iter().flatten() {
        if let Some(row) = EARTH_STORM.get(usize::from(t).wrapping_sub(1)) {
            count_max = row[i - 1];
        }
    }
    Some((factor, count_max, life / count_max))
}

/// -17 when a placed skill is within 300 of the cast cell.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    blocked(w, s, arg, 300)
}

/// A storm at the cast cell; its ticker (due 0, period `lifetime / count_max` ms) runs Fire ticks. RNG: none here.
// intentional: `count` starts at 1, so the storm hits `count_max - 1` times
// the PC check comes before the placement: a non-PC caster places nothing
// level 0 or above 5 places nothing (no division by zero, no read past the tables)
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let Some((factor, count_max, period)) = table(w, s, lv) else { return };
    let st = Storm { caster: s, actor: s, arg: arg.partial_clone(), count: 1, count_max, factor, element: Element::Fire };
    place(w, s, arg, "LavaFlow", period, st);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 (`count_max` 4, period 1125): only three Fire hits (count starts at 1), then the storm goes.
    #[tokio::test(start_paused = true)]
    async fn lava_flow_lv1_count_starts_at_one() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3265, 1, pc, Some(mob)), 0);
        let n = fx.t.w.actors.len();
        fx.script(MAG.into_iter().cycle().take(6));
        let mut a = run_at(&mut fx, 3265, 1, pc, mob, mob);
        assert_eq!(try_cast(&mut fx.t.w, pc, None, &mut a), -17);
        fx.t.advance(2 * 1125).await;
        fx.rng_args();
        let tr = core(&mut fx);
        assert_eq!(tr.iter().filter(|t| **t == mag(1, Element::Fire, 1.0)).count(), 3, "{tr:?}");
        assert_eq!(fx.t.w.actors.len(), n + 1);
        fx.t.advance(1125).await;
        assert_eq!(fx.t.w.actors.len(), n);
        fx.check_clean("3265");
    }

    #[test]
    fn lava_flow_tables_and_bounds() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(table(&fx.t.w, pc, 5), Some((1.0, 6, 1000)));
        assert_eq!(table(&fx.t.w, pc, 0), None);
        assert_eq!(table(&fx.t.w, pc, 6), None);
        let mk = |id, lv| skill(id, 1).map(|mut k| {
            std::sync::Arc::make_mut(&mut k.data).lv = lv;
            k
        });
        if let (Some(a), Some(b)) = (mk(3013, 1), mk(3049, 4)) {
            let p = fx.t.w.pc_mut(pc).expect("pc");
            p.skills_reserve.insert(3013, a);
            p.skills2.insert(3049, b);
        }
        assert_eq!(table(&fx.t.w, pc, 5), Some((2.0, 10, 600)));
        let n = fx.t.w.actors.len();
        run_at(&mut fx, 3265, 0, pc, mob, mob);
        run_at(&mut fx, 3265, 1, mob, pc, pc);
        assert_eq!(fx.t.w.actors.len(), n);
    }
}
