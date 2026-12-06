//! Elementaler skill 3260: Catling Gun, a placed turret that fires Fire Bolts at the target.
//! Registered ids: 3260.

use lumeris_db::data::gd;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::flag;
use lumeris_map_core::events::SkillArgType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::current_key;
use lumeris_map_core::world::spatial::distance;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `(factor, count_max)` of the turret by level; outside 1..5 it is 1.0 and 3.
// intentional: the fire-skill level tiers can never pass their first test, so the tier factor is always 1.0 (the
// unused level sum is not computed)
fn table(lv: u8) -> (f32, i32) {
    match lv {
        1 => (1.6, 4),
        2 => (1.7, 5),
        3 => (1.8, 5),
        4 => (1.9, 6),
        5 => (2.0, 7),
        _ => (1.0, 3),
    }
}

struct St {
    s: ActorKey,
    aim: ActorKey,
    body: ActorKey,
    fb: SkillArg,
    count: i32,
    count_max: i32,
    factor: f32,
}

/// A skill actor (skill 7700 lv 1, named `NOT_SHOW_DISAPPEAR`) on `d`'s cell; its ticker (due 500, period 1000 ms)
/// fires Fire Bolts at `d`. RNG: none here.
// the PC check comes before the placement: a non-PC caster places nothing and leaves no turret behind
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let (Some(map_id), Some((x, y))) = (w.resolve(s).map(|a| a.actor.map_id), w.resolve(d).map(|a| (a.actor.x, a.actor.y))) else { return };
    let skill = gd().skills.get_skill(7700, 1).unwrap_or_default();
    let Some(body) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    if let Ok(a) = w.actor_mut(body) {
        a.name = "NOT_SHOW_DISAPPEAR".into();
    }
    let (factor, count_max) = table(lv);
    let st = St { s, aim: d, body, fb: SkillArg::default(), count: 0, count_max, factor };
    Ticker::new("CatlingGun", st, tick).start(w, 500, 1000);
}

fn end(w: &mut World, st: &St, me: TaskId) {
    ground::remove(w, st.body);
    w.deactivate_task(me);
}

/// While `count <= count_max`, a Fire Bolt (3009 lv 1, cast by the turret, x/y 255) hits `d` when within 600 of the
/// turret: `magic_attack_1(Fire, factor)` from the caster, SKILL from the turret; a kill (`flag` holding exactly
/// DIE|HP_DAMAGE|ATTACK_EFFECT) removes the turret. Past `count_max` the turret is removed.
/// RNG: per shot [magic attack draws].
fn tick(w: &mut World, st: &mut St, me: TaskId) -> HResult {
    if st.count > st.count_max {
        end(w, st, me);
        return Ok(());
    }
    // an aim that has left the world counts as out of range, so nothing shoots at a stale position
    if w.resolve(st.aim).is_some() && distance(w, st.body, st.aim) <= 600 {
        let id = |k| current_key(w, k).map_or(0, |k| k.id.0);
        st.fb.skill = gd().skills.get_skill(3009, 1);
        st.fb.arg_type = SkillArgType::Active;
        (st.fb.s_actor, st.fb.d_actor) = (id(st.body), id(st.aim));
        (st.fb.x, st.fb.y) = (255, 255);
        magic_attack_1(w, st.s, st.aim, &mut st.fb, Element::Fire, st.factor);
        ground::send_skill(w, st.body, &st.fb, true);
        if st.fb.flag.contains(&(flag::DIE | flag::HP_DAMAGE | flag::ATTACK_EFFECT)) {
            end(w, st, me);
        }
    }
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 (k 1.6, `count_max` 4): five shots at 500, 1500, …, 4500 ms, the turret is removed at 5500.
    #[tokio::test(start_paused = true)]
    async fn catling_gun_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 3260, 1, pc, Some(mob)), 0);
        let n = fx.t.w.actors.len();
        run(&mut fx, 3260, 1, pc, mob);
        assert_eq!(fx.trace(), [Tr::Task { name: "CatlingGun".into(), due: 500 }]);
        assert_eq!(fx.t.w.actors.len(), n + 1);
        fx.script(MAG.into_iter().cycle().take(10));
        fx.t.advance(500 + 4000).await;
        fx.rng_args();
        let tr = core(&mut fx);
        assert_eq!(tr.iter().filter(|t| **t == mag(1, Element::Fire, 1.6)).count(), 5, "{tr:?}");
        assert_eq!(fx.t.w.actors.len(), n + 1);
        fx.t.advance(1000).await;
        assert_eq!(fx.t.w.actors.len(), n);
        fx.check_clean("3260");
    }

    /// A mob caster places nothing.
    #[test]
    fn catling_gun_non_pc_caster_fix() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let n = fx.t.w.actors.len();
        run(&mut fx, 3260, 1, mob, pc);
        assert_eq!(fx.t.w.actors.len(), n);
        assert!(fx.trace().is_empty());
    }

    /// intentional: learned fire skills (total level 30) leave the tier factor at 1.0, so lv 3 shoots k 1.8.
    #[tokio::test(start_paused = true)]
    async fn catling_gun_tier_factor() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        for id in [3006, 3013, 3009, 3016, 3011, 3008] {
            if let Some(mut k) = skill(id, 5) {
                std::sync::Arc::make_mut(&mut k.data).lv = 5;
                fx.t.w.pc_mut(pc).expect("pc").skills.insert(id, k);
            }
        }
        run(&mut fx, 3260, 3, pc, mob);
        fx.script(MAG);
        fx.t.advance(500).await;
        fx.rng_args();
        assert_eq!(core(&mut fx).into_iter().filter(|t| matches!(t, Tr::Magic { .. })).collect::<Vec<_>>(), [mag(1, Element::Fire, 1.8)]);
    }
}
