//! Mystic Shine: a placement at the caster that deals holy damage and pushes enemies back on every tick.
//! Registered ids: 3393.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::concrete::is_boss;
use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_map_core::ids::TaskId;
use lumeris_skill::kit::{Ticker, area, default_buff, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::{place, skill_in_range};

// intentional: lv 2 lasts 2000 ms, not 20000; the client shows that duration.
const LIFETIME: [i32; 6] = [0, 15000, 2000, 25000, 30000, 35000];

/// -30 while "HeroesProtection" is on the caster; another placement within 300 of the caster → -17.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "HeroesProtection") {
        return -30;
    }
    let Some((_, x, y)) = pos(w, s) else { return 0 };
    if skill_in_range(w, s, x, y, 300) { -17 } else { 0 }
}

/// Applies "HeroesProtection" to the caster for `LIFETIME[lv]` ms, places a skill actor at the caster and runs a
/// ticker (first tick at once, period 250 ms) for 40 + 20 * lv ticks of holy magic 1 + 0.5 * lv. No random draws
/// here (see [`tick`]).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // A level above 5 does nothing.
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    additions::apply(w, s, default_buff(arg.skill.clone(), "HeroesProtection", life, life, FnBehavior::default()));
    let Some((map_id, x, y)) = pos(w, s) else { return };
    let Some(placement) = place(w, s, arg, map_id, x, y) else { return };
    let count_max = if (1..=5).contains(&lv) { 40 + 20 * i32::from(lv) } else { 3 };
    let st = Shine { s, placement, arg: arg.partial_clone(), count: 0, count_max, factor: 1.0f32 + 0.5 * f32::from(lv) };
    Ticker::new("Activator", st, tick).start(w, 0, 250);
}

struct Shine {
    s: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    count: i32,
    count_max: i32,
    factor: f32,
}

/// While ticks remain: holy magic on the valid attack targets within 400 of the placement, then every non-boss
/// valid attack target within 300 is pushed back 2 from the caster, and SKILL goes out from the placement. Then the
/// task stops and the placement is removed. Random draws: those of `magic_attack_6`, per tick.
fn tick(w: &mut World, st: &mut Shine, me: TaskId) -> HResult {
    if st.count < st.count_max {
        let list = area::targets(w, st.s, st.placement, 400, false);
        st.arg.affected_actors.clear();
        magic_attack_6(w, st.s, &list, &mut st.arg, Element::Holy, st.factor);
        for i in area::targets(w, st.s, st.placement, 300, false) {
            if !is_boss(w, i) {
                push_back(w, st.s, i, 2);
            }
        }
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

    /// lv 2: HeroesProtection for 2000 ms, as intended; a placement at the caster; the first tick at 0 ms hits the
    /// mob with holy 2 and pushes it back.
    #[tokio::test(start_paused = true)]
    async fn mystic_shine_lv2_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        // applying HeroesProtection recomputes the PC status: matk 1..4
        fx.script([1, 0]);
        assert_eq!(cast(&mut fx, 3393, 2, pc, mob), 0);
        assert_eq!(
            fx.trace(),
            [
                Tr::Apply { name: "HeroesProtection".into(), target: pc, life: 2000 },
                Tr::Task { name: "Activator".into(), due: 0 }
            ]
        );
        assert_eq!(placed(&fx).len(), 1);
        fx.t.advance(1).await;
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Magic { n: 1, element: Element::Holy as u8, k: 2.0 }));
        assert!(tr.iter().any(|t| matches!(t, Tr::PushBack { .. })));
        assert_eq!(fx.rng_args(), [(1, 4), (0, 6000)]);
        assert_eq!(tc(&mut fx, 3393, 2, pc, mob), -30);
    }

    /// lv 1 runs 60 ticks of 250 ms, then the placement is deleted.
    #[tokio::test(start_paused = true)]
    async fn mystic_shine_lv1_expires() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.rng_test.strict = false;
        cast(&mut fx, 3393, 1, pc, mob);
        fx.t.advance(60 * 250 - 1).await;
        assert_eq!(placed(&fx).len(), 1);
        fx.t.advance(1).await;
        assert!(placed(&fx).is_empty());
    }
}
