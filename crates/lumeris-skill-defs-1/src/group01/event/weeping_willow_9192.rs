//! Weeping Willow: a ground willow that heals players around it every 5 s for 60 s.
//! Registered ids: 9192.

use lumeris_db::global::ActorType;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::fix_attack_2;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a ground skill actor at the target cell (coordinates from the caster's map, placed on `d`'s map) with
/// `HandlerKind::Null`, then starts the ticker (due 1000 ms, period 5000 ms). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(map_id) = w.resolve(d).map(|a| a.actor.map_id) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    Ticker::new("WeepingWillow", Willow { s, actor, arg: arg.partial_clone(), lifetime: 60000 }, tick).start(w, 1000, PERIOD_MS);
}

const PERIOD_MS: i32 = 5000;

struct Willow {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    lifetime: i32,
}

/// While lifetime remains, every PC, pet or shadow within 200 of the willow is healed 100 (`fix_attack_2`, Holy,
/// -100) and SKILL goes out from the willow; then the task stops and the willow is deleted. RNG: [`fix_attack_2`
/// draws, fixed attack] per tick.
fn tick(w: &mut World, st: &mut Willow, me: TaskId) -> HResult {
    if st.lifetime <= 0 {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    st.lifetime -= PERIOD_MS;
    let list: Vec<_> = area::area(w, st.actor, 200, false)
        .into_iter()
        .filter(|&a| w.resolve(a).is_some_and(|a| matches!(a.actor.actor_type(), ActorType::Pc | ActorType::Pet | ActorType::Shadow)))
        .collect();
    fix_attack_2(w, st.s, &list, &mut st.arg, Element::Holy, -100f32);
    ground::send_skill(w, st.actor, &st.arg, false);
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// Placed on the PC's cell: 12 healing ticks (1 s, then every 5 s), the 13th deletes the willow.
    #[tokio::test(start_paused = true)]
    async fn weeping_willow_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 9192).expect("9192 registered");
        let pc = fx.pc;
        let mut arg = fx.arg(9192, 1, pc, pc);
        let info = fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.info).expect("map");
        (arg.x, arg.y) = (pos_x16to8(10050, info.width), pos_y16to8(10050, info.height));
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Task { name: "WeepingWillow".into(), due: 1000 }]);
        fx.script(vec![6000; 12]);
        fx.t.advance(1000 + 12 * 5000).await;
        assert_eq!(fx.rng_args().len(), 12);
        let tr = fx.trace();
        assert_eq!(tr.iter().filter(|t| matches!(t, Tr::Fix { dmg: -100 })).count(), 12);
        assert_eq!(fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.actors_by_id.len()), Some(3));
    }
}
