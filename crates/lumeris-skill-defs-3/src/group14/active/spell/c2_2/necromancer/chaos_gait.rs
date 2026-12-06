//! Chaos Gait: a placement at the target that hits the area around the target with dark magic several times.
//! Registered ids: 3332.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::ids::TaskId;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::{at, occupied, place};

const TIMES: [i32; 6] = [0, 6, 7, 8, 9, 10];
const TIME: [i32; 6] = [0, 4000, 4500, 5000, 5500, 5500];

/// A non-stackable placement within 200 of `d` → -17; a missing target → 0.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    match d.and_then(|d| pos(w, d)) {
        Some((_, x, y)) if occupied(w, s, x, y, 200) => -17,
        _ => 0,
    }
}

/// Places a skill actor of `s` at `d` and starts the ticker: due 0, period `time / times` (integer division) =
/// 666/642/625/611/550 ms, `times` ticks at `factor = 0.1 + 0.5 * lv`. No random draws here.
// lv 0 (zero ticks) and levels above 5 are rejected before anything is placed, so no placement is left behind
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(times), Some(time)) = (at(&TIMES, lv).filter(|&t| t > 0), at(&TIME, lv)) else {
        return;
    };
    let Some(p) = pos(w, d) else { return };
    let Some(placement) = place(w, arg.skill.clone(), s, p) else {
        return;
    };
    let st = Gait {
        s,
        d,
        placement,
        arg: arg.partial_clone(),
        factor: 0.1f32 + 0.5f32 * f32::from(lv),
        times,
        now: 0,
    };
    Ticker::new("Activator", st, tick).start(w, 0, time / times);
}

struct Gait {
    s: ActorKey,
    d: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    factor: f32,
    times: i32,
    now: i32,
}

/// `times` ticks: the valid attack targets within 200 of the target's current position that are not dead take
/// dark magic at `factor`, then the skill packet from the placement; afterwards the placement is removed.
/// Random draws: those of `magic_attack_6`, per tick.
// intentional: the area follows the target, not the placement
fn tick(w: &mut World, st: &mut Gait, me: TaskId) -> HResult {
    if st.now < st.times {
        let list: Vec<_> = area::targets(w, st.s, st.d, 200, true)
            .into_iter()
            .filter(|&a| {
                w.resolve(a)
                    .is_some_and(|x| !x.actor.buff.test(BuffFlag::Dead))
            })
            .collect();
        magic_attack_6(w, st.s, &list, &mut st.arg, Element::Dark, st.factor);
        ground::send_skill(w, st.placement, &st.arg, false);
        st.now += 1;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 on the mob: 6 ticks of dark magic (0.6) every 666 ms from 0 ms, then the placement goes.
    #[tokio::test(start_paused = true)]
    async fn chaos_gait_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().repeat(6));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3332, 1, pc, mob), 0);
        let [p] = placed(&fx)[..] else {
            panic!("one placement")
        };
        assert_eq!(
            fx.trace(),
            [Tr::Task {
                name: "Activator".into(),
                due: 0
            }]
        );
        fx.t.advance(0).await;
        let relement = Tr::Remove {
            name: "Relement".into(),
        };
        assert_eq!(
            fx.trace(),
            [
                Tr::Area {
                    center: MOB_POS,
                    r: 200,
                    n: 4
                },
                magic(1, Element::Dark, 0.6),
                relement
            ]
        );
        fx.t.advance(666 * 5).await;
        assert_eq!(fx.trace().len(), 15);
        assert!(fx.t.w.resolve(p).is_some());
        fx.t.advance(666).await;
        assert!(fx.t.w.resolve(p).is_none());
        assert_eq!(fx.rng_args().len(), 12);
        fx.check_clean("3332 lv1");
    }

    /// A placement within 200 of the target blocks a second cast.
    #[tokio::test(start_paused = true)]
    async fn chaos_gait_try_cast_occupied() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().repeat(6));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3332, 1, pc, mob), 0);
        assert_eq!(try_cast(&mut fx, 3332, 1, pc, mob), -17);
    }

    /// lv 0 has no ticks and places nothing.
    #[test]
    fn chaos_gait_lv0_places_nothing() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3332, 0, pc, mob);
        assert!(placed(&fx).is_empty());
    }
}
