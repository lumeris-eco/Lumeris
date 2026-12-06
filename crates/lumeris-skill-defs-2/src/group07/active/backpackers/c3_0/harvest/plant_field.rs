//! Harvest skill Plant Field: a placed field that hits and may petrify the mobs on it.
//! Registered ids: 2546.
//!
//! Also re-exports `local_rnd`, the local random stream (separate from the world RNG) used by Plant Field and Skill
//! Forbid.


use lumeris_map_core::combat::additions::{self, concrete::stone};
use lumeris_map_core::combat::damage::{AttackResult, DefType, calc_damage_1, fix_attack_1};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target, show_vessel};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_map_core::HResult;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

pub(crate) use lumeris_map_core::world::rng::local_rnd;
#[cfg(test)]
pub(crate) use lumeris_map_core::world::rng::LOCAL;

/// -17 when a placed skill is within 300 of the target cell.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let (Some(map_id), Some((x, y))) = (w.resolve(s).map(|a| a.actor.map_id), area::ground(w, s, arg)) else { return 0 };
    if check_actor_skill_in_range(w, map_id, x, y, 300) { -17 } else { 0 }
}

struct St {
    caster: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    factor: f32,
    lv: u8,
    count: i32,
    count_max: i32,
}

/// Places a skill actor at the target cell and ticks every 150 ms, starting at 0.
/// RNG: five local draws `local_rnd(1080,1200)`, `(675,750)`, `(738,820)`, `(675,750)`, `(720,800)` (upper bound
/// exclusive; all five drawn, the one at `[lv]` kept). Per tick, per valid mob within 200 of the placement: the stone
/// roll `rnd(0,99)` → [damage calculation, physical] → [damage calculation, magic] → [fix attack draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(map_id), Some((x, y)), Some(skill)) = (w.resolve(s).map(|a| a.actor.map_id), area::ground(w, s, arg), arg.skill.clone())
    else {
        return;
    };
    let level = skill.level;
    // intentional: a level past the table ends the skill here, before the placement and the local draws
    let Some(&count_max) = [0, 2, 3, 3, 5, 5].get(usize::from(lv)) else { return };
    let Some(actor) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let f = [0, local_rnd(1080, 1200), local_rnd(675, 750), local_rnd(738, 820), local_rnd(675, 750), local_rnd(720, 800)];
    #[allow(clippy::cast_precision_loss)]
    let factor = f[usize::from(lv)] as f32 / 100.0;
    let st = St { caster: s, actor, arg: arg.partial_clone(), factor, lv: level, count: 0, count_max };
    Ticker::new("PlantField", st, tick).start(w, 0, 150);
}

/// `count_max` damage ticks, then the placement is removed.
fn tick(w: &mut World, st: &mut St, me: TaskId) -> HResult {
    if st.count >= st.count_max {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
        return Ok(());
    }
    let list = area::area(w, st.actor, 200, false);
    st.arg.affected_actors.clear();
    let lv = i32::from(st.lv);
    for i in list {
        if w.resolve(i).is_none_or(|a| a.actor.as_mob().is_none()) || !check_valid_attack_target(w, st.caster, i) {
            continue;
        }
        // first draw per mob: the stone roll
        if can_addition_apply_default(w, st.caster, i, DefaultAdditions::Stone, 20 * lv) {
            let b = stone(w, st.arg.skill.clone(), i, 750 + 250 * lv);
            additions::apply(w, i, b);
        }
        // intentional: the "physical" half also uses `DefType::MDef`
        let m = calc_damage_1(w, true, st.caster, i, Some(&mut st.arg), DefType::MDef, Element::Neutral, 0, st.factor, 0.0);
        let g = calc_damage_1(w, false, st.caster, i, Some(&mut st.arg), DefType::MDef, Element::Neutral, 0, st.factor, 0.0);
        let sum = m.wrapping_add(g);
        #[allow(clippy::cast_precision_loss)]
        fix_attack_1(w, st.caster, i, &mut st.arg, Element::Holy, sum as f32);
        show_vessel(w, i, sum, 0, 0, AttackResult::Hit);
    }
    ground::send_skill(w, st.actor, &st.arg, false);
    st.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::events::SkillArgType;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::arg_lv;

    /// Cast cell `(x, y)` of `PC_POS` on the 256x256 fixture map.
    pub(crate) const PC_CELL: (u8, u8) = (228, 28);

    fn local(v: &[i32]) {
        LOCAL.with(|q| q.borrow_mut().extend(v.iter().copied()));
    }

    /// lv 1 on the PC's cell: factor 11.0 from the first local draw; two ticks hit the adjacent mob (stone roll
    /// fails), then the placement is deleted at 300 ms.
    #[tokio::test(start_paused = true)]
    async fn plant_field_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        local(&[1100, 700, 800, 700, 750]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = arg_lv(&fx, 2546, 1, pc, pc);
        (arg.x, arg.y) = PC_CELL;
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Task { name: "PlantField".into(), due: 0 }]);
        assert_eq!(try_cast(&mut fx.t.w, pc, None, &mut arg), -17, "a placement within 300 blocks the next one");
        let tick = [99, 6, 10, 40, 17, 0, 6, 10, 40, 17, 0, 6000];
        fx.script(tick.iter().chain(&tick).copied());
        fx.t.advance(0).await;
        fx.t.advance(150).await;
        fx.rng_args();
        let one = [Tr::Fix { dmg: 0 }, Tr::Magic { n: 1, element: Element::Holy as u8, k: 0.0 }, Tr::Remove { name: "Relement".into() }];
        assert_eq!(fx.trace(), [one.clone(), one].concat());
        let before = fx.t.w.actors.len();
        fx.t.advance(150).await;
        assert_eq!(fx.t.w.actors.len(), before - 1);
        assert!(fx.t.w.actor(mob).is_ok());
        fx.check_clean("2546 lv1");
    }

    /// `partial_clone` drops the cast's delay, attack type, delay rate, result and result lists.
    #[test]
    fn partial_clone_keeps_only_the_cloned_fields() {
        let arg = SkillArg {
            arg_type: SkillArgType::Cast,
            s_actor: 1,
            d_actor: 2,
            x: 3,
            y: 4,
            attack_type: 2,
            delay: 1500,
            delay_rate: 4.5,
            result: -3,
            hp: vec![10],
            flag: vec![1],
            ..SkillArg::default()
        };
        let c = arg.partial_clone();
        assert_eq!((c.arg_type, c.s_actor, c.d_actor, c.x, c.y), (SkillArgType::Cast, 1, 2, 3, 4));
        assert_eq!((c.attack_type, c.delay, c.delay_rate, c.result), (0, 0, 1.0, 0));
        assert!(c.hp.is_empty() && c.flag.is_empty());
    }

    #[test]
    fn local_rnd_upper_bound_is_exclusive() {
        for _ in 0..100 {
            assert!((5..7).contains(&local_rnd(5, 7)));
        }
        assert_eq!(local_rnd(3, 3), 3);
    }
}
