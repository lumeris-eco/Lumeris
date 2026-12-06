//! Monster skill 7607: a fire ring on the target that spares its centre row and column.
//! Registered ids: 7607.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

/// Copies the ids, skill, cast cell and `arg_type` of a cast arg; hp/mp/sp/flag start fresh.
/// The copy owns its `affected_actors`, so the skill-cast entry added after `proc` is not seen by an empty
/// first tick; share the list instead if a client capture shows that packet.
pub(crate) fn clone_arg(arg: &SkillArg) -> SkillArg {
    SkillArg {
        s_actor: arg.s_actor,
        d_actor: arg.d_actor,
        skill: arg.skill.clone(),
        x: arg.x,
        y: arg.y,
        arg_type: arg.arg_type,
        affected_actors: arg.affected_actors.clone(),
        ..SkillArg::default()
    }
}

/// State of the repeating damage ticker.
struct Activator {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    lifetime: i32,
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Places a skill actor at the position of `d` and starts the ticker (due 0, period 1000 ms, lifetime 10000 ms).
/// RNG: none here.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // a target that is gone places nothing
    let Some(da) = w.resolve(d) else { return };
    let (x, y) = (da.actor.x, da.actor.y);
    // placed on the caster's map, which is the target's map in practice
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Activator { s, actor, arg: clone_arg(arg), lifetime: 10000 };
    Ticker::new("Activator", st, tick).start(w, 0, 1000);
}

/// Each second while lifetime > 0: every valid attack target within 100 of the skill actor that is off its row
/// and column takes `magic_attack_6(Fire, 2.1)`; once lifetime runs out the actor is deleted.
/// RNG: [`magic_attack_6` draws] per damage tick.
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    let Some(p) = w.resolve(st.actor).map(|a| (a.actor.x, a.actor.y)) else {
        w.deactivate_task(me);
        return Ok(());
    };
    if st.lifetime > 0 {
        let list: Vec<_> = area::area(w, st.actor, 100, false)
            .into_iter()
            // intentional: a target must differ in both x and y, so the whole centre row and column are spared
            .filter(|&a| check_valid_attack_target(w, st.s, a) && w.resolve(a).is_some_and(|x| x.actor.x != p.0 && x.actor.y != p.1))
            .collect();
        if !list.is_empty() {
            magic_attack_6(w, st.s, &list, &mut st.arg, Element::Fire, 2.1f32);
        }
        st.lifetime -= 1000;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::actor::Actor;
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Number of live skill placements.
    pub(crate) fn placements(fx: &SkillFixture) -> usize {
        fx.t.w.actors.values().filter(|a| matches!(a.actor, Actor::Skill(_))).count()
    }

    /// Mob casts on the PC: the wall sits on the PC. PC, mob and partner share its row or column and are spared; a
    /// second PC on the diagonal cell takes 10 Fire ticks (t = 0..9 s), the wall is deleted on the 11th tick.
    #[tokio::test(start_paused = true)]
    async fn mob_doughnut_fire_wall_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let (_, diag) = fx.t.add_pc(FIXTURE_MAP, PC_POS.0 + 100, PC_POS.1 + 100);
        if let Ok(a) = fx.t.w.actor_mut(diag) {
            (a.hp, a.max_hp) = (100_000, 100_000);
        }
        // one matk roll per tick; damage stays under max HP / 100, so no armor-wear roll
        fx.script([MAG; 10]);
        cast(&mut fx, 7607, mob, pc, 1);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        assert_eq!(placements(&fx), 1);
        assert!(fx.t.w.rng_test.args().is_empty(), "first tick on the next scheduler pass");
        fx.t.advance(0).await;
        fx.t.advance(9_000).await;
        assert_eq!(fx.rng_args(), [(0, 0); 10]);
        let magic = Tr::Magic { n: 1, element: Element::Fire as u8, k: 2.1 };
        assert_eq!(fx.trace().into_iter().filter(|t| *t == magic).count(), 10);
        assert_eq!(placements(&fx), 1);
        fx.t.advance(1_000).await;
        assert_eq!(placements(&fx), 0);
        assert!(fx.t.w.actor(diag).is_ok_and(|a| a.hp < 100_000));
        fx.check_clean("7607");
    }

    /// The centre row and column are spared: nobody off the diagonal is hit.
    #[tokio::test(start_paused = true)]
    async fn mob_doughnut_fire_wall_spares_row_and_column() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        cast(&mut fx, 7607, mob, pc, 1);
        fx.trace();
        fx.t.advance(10_000).await;
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
        assert_eq!(placements(&fx), 0);
    }

    /// A target that is gone places nothing.
    #[test]
    fn mob_doughnut_fire_wall_gone_target_aborts() {
        let mut fx = SkillFixture::new();
        let (mob, partner) = (fx.mob, fx.partner);
        ground::remove(&mut fx.t.w, partner);
        fx.script([]);
        cast(&mut fx, 7607, mob, partner, 1);
        assert!(fx.trace().is_empty());
        assert_eq!(placements(&fx), 0);
    }
}
