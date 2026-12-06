//! Hawkeye skill 2515: the bomb of Time Bomb, one hit on the target after 1000 ms.
//! Registered ids: 2515.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a field actor at `d` and a one-shot ticker (due 1000 ms) with factor `3.5 + 0.7 * lv`. RNG: none at cast.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some((map_id, x, y)) = w.resolve(d).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Bomb { caster: s, d, actor, arg: arg.partial_clone(), factor: 3.5f32 + 0.7f32 * f32::from(lv) };
    Ticker::new("TimeBombSEQ", st, tick).start(w, 1000, 0);
}

struct Bomb {
    caster: ActorKey,
    d: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    factor: f32,
}

/// One physical attack on `d` with the weapon element and the factor, the SKILL event from the bomb, then the bomb
/// goes. RNG: [`physical_attack_1` draws].
fn tick(w: &mut World, st: &mut Bomb, me: TaskId) -> HResult {
    let e = weapon_element(w, st.caster);
    physical_attack_1(w, st.caster, st.d, &mut st.arg, e, st.factor);
    ground::send_skill(w, st.actor, &st.arg, false);
    w.deactivate_task(me);
    ground::remove(w, st.actor);
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// lv 1: nothing at cast; at 1000 ms one hit with k 4.2, then the bomb goes.
    #[tokio::test(start_paused = true)]
    async fn time_bomb_seq_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2515, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "TimeBombSEQ".into(), due: 1000 }]);
        let bomb = fx.t.w.actors.values().find(|a| matches!(a.actor, lumeris_db::actor::Actor::Skill(_))).map(|a| a.rt.key);
        fx.t.advance(1_001).await;
        fx.rng_args();
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Phys { n: 1, atk_bonus, .. } if (*atk_bonus - 4.2).abs() < 1e-5)));
        assert!(fx.t.w.resolve(bomb.expect("bomb")).is_none());
    }
}
