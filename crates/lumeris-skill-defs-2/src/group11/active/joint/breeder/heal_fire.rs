//! Breeder skill 2446: Heal Fire, a campfire that heals the PCs and pets around it.
//! Registered ids: 2446.

use lumeris_db::global::ActorType;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::fix_attack_2;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// -17 when a skill actor is within 200 of the ground cell.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return 0 };
    match area::ground(w, s, arg) {
        Some((x, y)) if check_actor_skill_in_range(w, map_id, x, y, 200) => -17,
        _ => 0,
    }
}

/// Places a field actor at the ground cell (on `d`'s map) and a ticker (due 0, period 3000 ms) for 60 s.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(map_id) = w.resolve(d).map(|a| a.actor.map_id) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    Ticker::new("HealFire", Fire { caster: s, actor, arg: arg.partial_clone(), lifetime: 60000 }, tick).start(w, 0, 3000);
}

struct Fire {
    caster: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    lifetime: i32,
}

/// The PCs of `area::area(fire, 250)` heal 20 (a Holy fixed attack of -20), SKILL event, the pets heal 50, SKILL
/// event again (both always sent). RNG: none.
fn tick(w: &mut World, st: &mut Fire, me: TaskId) -> HResult {
    if st.lifetime <= 0 {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    let (mut pcs, mut pets) = (Vec::new(), Vec::new());
    for act in area::area(w, st.actor, 250, false) {
        match w.resolve(act).map(|a| a.actor.actor_type()) {
            Some(ActorType::Pc) => pcs.push(act),
            Some(ActorType::Pet) => pets.push(act),
            _ => {}
        }
    }
    if !pcs.is_empty() {
        fix_attack_2(w, st.caster, &pcs, &mut st.arg, Element::Holy, -20.0);
    }
    ground::send_skill(w, st.actor, &st.arg, false);
    if !pets.is_empty() {
        fix_attack_2(w, st.caster, &pets, &mut st.arg, Element::Holy, -50.0);
    }
    ground::send_skill(w, st.actor, &st.arg, false);
    st.lifetime -= 3000;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// 20 ticks (0..57 s) heal the PC; the fire goes at 60 s; a second fire next to it is refused (-17).
    #[tokio::test(start_paused = true)]
    async fn heal_fire_trace() {
        let mut fx = SkillFixture::new();
        // the heal draws (matk, weapon wear) are not under test here
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = arg_at_pc(&fx, 2446);
        assert_eq!(cast_with(&mut fx, arg, 2446, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "HealFire".into(), due: 0 }]);
        fx.t.advance(1).await;
        assert!(fx.trace().contains(&Tr::Fix { dmg: -20 }));
        let arg = arg_at_pc(&fx, 2446);
        assert_eq!(cast_with(&mut fx, arg, 2446, pc, mob, 1).0, -17);
        fx.t.advance(60_100).await;
        let fixes = fx.trace().iter().filter(|t| **t == Tr::Fix { dmg: -20 }).count();
        assert_eq!(fixes, 19);
        let arg = arg_at_pc(&fx, 2446);
        assert_eq!(cast_with(&mut fx, arg, 2446, pc, mob, 1).0, 0);
    }
}
