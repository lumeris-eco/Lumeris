//! Element Memory: a placement on the target that hits it repeatedly with the caster's weapon element.
//! Registered ids: 3433.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill_util::SkillList;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_map_core::world::spatial::distance;
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::kit::common::pos;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{at, has_skill, place};

const FACTOR: [f32; 6] = [0.0, 2.6, 3.6, 4.6, 5.6, 6.6];
const EXTRA: [i32; 6] = [0, 1, 2, 3, 3, 4];
const KILLED: u32 = flag::DIE | flag::HP_DAMAGE | flag::ATTACK_EFFECT;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor owned by **`d`** (not the caster) at `d`, named "ElementMemory", then runs a ticker (first
/// tick after 100 ms, period 200 ms). Factor by the weapon element: Dark/Holy 0.2, the four elements `FACTOR[lv]`,
/// else 0.1; with skill 3409 at level L, + 0.5 + 0.1 * L and `EXTRA[L]` more hits on top of the base 3.
/// No random draws here.
// A non-PC caster, a level above 5 or skill 3409 above lv 5 places nothing, so no placement is left behind.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(pc) = w.pc(s) else { return };
    let mut attacks = 3;
    let mut factor = match weapon_element(w, s) {
        Element::Dark | Element::Holy => 0.2f32,
        Element::Earth | Element::Water | Element::Fire | Element::Wind => {
            let Some(f) = at(&FACTOR, lv) else { return };
            f
        }
        _ => 0.1f32,
    };
    if let Some(l) = has_skill(pc, 3409, SkillList::Skills3) {
        let Some(extra) = at(&EXTRA, l) else { return };
        factor += 0.5f32 + 0.1f32 * f32::from(l);
        attacks += extra;
    }
    let Some(p) = pos(w, d) else { return };
    let Some(body) = place(w, arg.skill.clone(), d, p) else {
        return;
    };
    if let Ok(a) = w.actor_mut(body) {
        a.name = "ElementMemory".into();
    }
    let st = Memory {
        s,
        d,
        body,
        arg: arg.partial_clone(),
        factor,
        attacks,
        count: 0,
    };
    Ticker::new("ActivatorB", st, tick).start(w, 100, 200);
}

struct Memory {
    s: ActorKey,
    d: ActorKey,
    body: ActorKey,
    arg: SkillArg,
    factor: f32,
    attacks: i32,
    count: i32,
}

/// Ticks while `count <= attacks`. With the target within 600 of the placement: magic of the caster's current
/// weapon element at the factor with the cast's arg, SKILL from the placement to everyone, effect 4353 on the
/// target; a killing hit ends it. Random draws: those of `magic_attack_1`, per hit.
fn tick(w: &mut World, st: &mut Memory, me: TaskId) -> HResult {
    if st.count > st.attacks {
        ground::remove(w, st.body);
        w.deactivate_task(me);
        return Ok(());
    }
    // a target that left the world counts as out of range
    if w.resolve(st.d).is_some() && distance(w, st.body, st.d) <= 600 {
        let e = weapon_element(w, st.s);
        magic_attack_1(w, st.s, st.d, &mut st.arg, e, st.factor);
        ground::send_skill(w, st.body, &st.arg, true);
        send_effect(w, st.d, 4353);
        if st.arg.flag.contains(&KILLED) {
            ground::remove(w, st.body);
            w.deactivate_task(me);
        }
    }
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 1, Neutral weapon (factor 0.1): 4 hits (count 0..=3) at 100/300/500/700 ms, deleted at 900.
    #[tokio::test(start_paused = true)]
    async fn element_memory_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().repeat(4));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3433, 1, pc, mob), 0);
        let [p] = placed(&fx)[..] else {
            panic!("one placement")
        };
        fx.t.advance(100).await;
        assert!(fx.trace().contains(&magic(1, Element::Neutral, 0.1)));
        fx.t.advance(600).await;
        assert!(fx.t.w.resolve(p).is_some());
        fx.t.advance(200).await;
        assert!(fx.t.w.resolve(p).is_none());
        assert_eq!(fx.rng_args().len(), 8);
    }
}
