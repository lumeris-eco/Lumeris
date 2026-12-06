//! Element Ball: a placed ball that hits the area around it with magic eight times.
//! Registered ids: 3296.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// State of the Element Ball ticker.
struct Activator {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    factor: f32,
    count: i32,
}

const TIMES: i32 = 8;

/// Places an actor at the cast cell and starts the ticker (due 0, period 7000 / 8 = 875 ms, 8 ticks). No random
/// draws here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the placement uses the caster's map, so a missing target is harmless
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Activator { s, actor, arg: arg.partial_clone(), factor: 1.0f32 + 0.2f32 * f32::from(lv), count: 0 };
    Ticker::new("Activator", st, tick).start(w, 0, 7000 / TIMES);
}

/// While `count < 8`: clears `affected_actors`, hits the valid attack targets within 300 of the placement with
/// magic at `factor`, sends the skill packet from the placement; then the task stops and the placement is removed.
/// Random draws: those of `magic_attack_6`, per tick.
// intentional: the element never rotates; every hit is Fire
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    if st.count < TIMES {
        st.arg.affected_actors.clear();
        let list = area::targets(w, st.s, st.actor, 300, false);
        magic_attack_6(w, st.s, &list, &mut st.arg, Element::Fire, st.factor);
        ground::send_skill(w, st.actor, &st.arg, false);
        st.count += 1;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 1 at the PC: 8 Fire hits on the mob (k 1.2) every 875 ms, deleted at the 9th tick.
    #[tokio::test(start_paused = true)]
    async fn element_ball_lv1_always_fire() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.hp, a.max_hp) = (1_000_000, 1_000_000);
        }
        fx.script([MAG; 8].concat());
        assert_eq!(cast_at_pc(&mut fx, 3296, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        fx.t.advance(0).await;
        fx.t.advance(875 * 7).await;
        assert_eq!(fx.rng_args().len(), 16);
        let k = 1.0f32 + 0.2f32 * 1.0;
        assert_eq!(fx.trace().iter().filter(|t| **t == magic(1, Element::Fire, k)).count(), 8);
        assert_eq!(placements(&fx), 1);
        fx.t.advance(875).await;
        assert_eq!(placements(&fx), 0);
        fx.check_clean("3296");
    }
}
