//! Guardian skill 2536: the follow-up of Fortress Circle, a healing field at the caster that also petrifies the
//! caster for damage immunity.
//! Registered ids: 2536.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i32_f32, cast_u32_f32};
use lumeris_map_core::combat::damage::AttackResult;
use lumeris_map_core::combat::skill_util::{SkillList, check_valid_attack_target, show_vessel};
use lumeris_map_core::events::EventType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::l10n::strings;
use lumeris_map_core::social::chat::send_system_text;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::broadcast::{broadcast, send_effect};
use lumeris_skill::kit::{Ticker, area, default_buff, ground};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use super::fortress_circle::spear_try_cast;
use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};
use crate::group10::active::fighter::c3_0::eraser::venom_blast::known_lv;

const FACTORS: [f32; 6] = [0.0, 0.02, 0.04, 0.01, 0.04, 0.05];
const PERIODS: [i32; 6] = [0, 1000, 1000, 500, 1000, 1000];
const TOTALS: [i32; 6] = [0, 6, 6, 9, 9, 14];
const KYRIE: [i32; 6] = [0, 5, 5, 6, 6, 7];
const COUNT_MAX: u32 = 13;
/// Bonus skill mastery (3170) in the second-job list or the dual job.
const MASTERY: &[SkillList] = &[SkillList::Skills2_1];

struct Field {
    caster: ActorKey,
    placed: ActorKey,
    arg: SkillArg,
    heal: f32,
    level: usize,
    count: u32,
}

/// Same check as 2535 (-5).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    spear_try_cast(w, s)
}

/// Places a heal field at the caster: due 0, `PERIODS[lv]`, 13 ticks; the heal per tick is
/// `max_hp * FACTORS[lv] (+ max_hp * 0.01 * mastery)`, fixed at cast time.
/// RNG: none.
// a non-PC caster places nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let level = usize::from(lv);
    // a level above 5 is past the tables and places nothing
    let (Some(&f), Some(&period)) = (FACTORS.get(level), PERIODS.get(level)) else { return };
    let Ok(p) = w.pc(s) else { return };
    let max_hp = p.max_hp as f32;
    let mut heal = max_hp * f;
    if let Some(m) = known_lv(p, 3170, MASTERY) {
        heal += max_hp * 0.01f32 * f32::from(m);
    }
    let Some(skill) = arg.skill.clone() else { return };
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(placed) = ground::place(w, skill, s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Field { caster: s, placed, arg: arg.partial_clone(), heal, level, count: 0 };
    Ticker::new("FortressCircleSEQ", st, tick).start(w, 0, period);
}

/// Allied PCs of `area::area(placed, 200)` are healed (and the caster gets its buff once), then the SKILL event and
/// `count += 1`; the 14th tick removes the field. RNG: none.
// intentional: an ally under NoRegen ends the whole tick (no SKILL event, no count increment)
fn tick(w: &mut World, st: &mut Field, me: TaskId) -> HResult {
    if st.count >= COUNT_MAX {
        w.deactivate_task(me);
        ground::remove(w, st.placed);
        return Ok(());
    }
    st.arg.affected_actors.clear();
    let add = cast_u32_f32(st.heal);
    for i in area::area(w, st.placed, 200, false) {
        if w.pc(i).is_err() || check_valid_attack_target(w, st.caster, i) {
            continue;
        }
        if w.resolve(i).is_some_and(|a| a.actor.buff.test(BuffFlag::NoRegen)) {
            return Ok(());
        }
        if let Ok(a) = w.actor_mut(i) {
            a.hp = a.hp.wrapping_add(add);
        }
        if i == st.caster && !additions::has(w, i, "FortressCircleSEQ") {
            let life = 1000 * TOTALS.get(st.level).copied().unwrap_or(0);
            let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
            additions::apply(w, i, default_buff(st.arg.skill.clone(), "FortressCircleSEQ", life, life, beh));
        }
        if let Ok(a) = w.actor_mut(i)
            && a.hp > a.max_hp
        {
            a.hp = a.max_hp;
        }
        show_vessel(w, i, cast_i32_f32(st.heal).wrapping_neg(), 0, 0, AttackResult::Hit);
        send_effect(w, i, 5262);
        broadcast(w, EventType::HpmpspUpdate, None, i, true);
    }
    ground::send_skill(w, st.placed, &st.arg, false);
    st.count += 1;
    Ok(())
}

/// Sets "MobKyrie" from `KYRIE`, tells a PC that the skill took effect, adds 100 to both reduce rates and raises the
/// Stone flag. No separate "Stone" addition is created here.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("MobKyrie", KYRIE.get(lv_index(c)).copied().unwrap_or(0));
    if w.pc(a).is_ok()
        && let (Some(sid), Some(fmt)) = (w.session_of(a), strings().skill_status_enter)
    {
        let name = c.skill.as_ref().map_or("", |k| k.data.name.as_str());
        send_system_text(w, sid, &fmt.replace("{0}", name));
    }
    c.set_var("PHYSICALDEF", 100);
    c.set_var("MAGICDEF", 100);
    if let Ok(x) = w.actor_mut(a) {
        x.status.physical_reduce_rate += 100.0;
        x.status.magic_reduce_rate += 100.0;
    }
    flag(w, a, BuffFlag::Stone, true);
    bc(w, a, true);
}

/// Removes any "Stone" addition, reverts the reduce rates, clears the Stone flag and broadcasts BUFF_CHANGE.
// intentional: a real petrify "Stone" from another source is removed too
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    additions::remove(w, a, "Stone");
    let (p, m) = (c.var("PHYSICALDEF") as f32, c.var("MAGICDEF") as f32);
    if let Ok(x) = w.actor_mut(a) {
        x.status.physical_reduce_rate -= p;
        x.status.magic_reduce_rate -= m;
    }
    flag(w, a, BuffFlag::Stone, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::stone;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    #[test]
    fn fortress_circle_seq_try_cast_needs_a_spear() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2536, 1, pc, pc), -5);
    }

    /// lv 1, `max_hp` 1000 at cast: heal 20 per tick on the caster, the caster's buff 6 s once.
    #[tokio::test(start_paused = true)]
    async fn fortress_circle_seq_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.max_hp = 1000;
            a.hp = 500;
        }
        run(&mut fx, 2536, 1, pc, pc);
        fx.t.advance(0).await;
        fx.t.advance(1).await;
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "FortressCircleSEQ".into(), target: pc, life: 6000 }));
        // the buff's status recalculation resets the fixture max_hp; the clamp uses the new value
        let hp = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.hp, a.max_hp)).expect("pc");
        let (h1, m) = hp(&fx);
        assert_eq!(h1, 520.min(m));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.buff.test(BuffFlag::Stone)), Ok(true));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 0;
        }
        fx.t.advance(1000).await;
        assert_eq!(hp(&fx).0, 20.min(m));
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Apply { .. })), "the buff is applied once");
        assert!(fx.rng_args().is_empty());
    }

    /// An ally under NoRegen stops the whole tick (no heal for anyone).
    #[tokio::test(start_paused = true)]
    async fn fortress_circle_seq_no_regen_aborts_tick() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.max_hp = 1000;
            a.hp = 500;
            a.buff.set(BuffFlag::NoRegen, true);
        }
        run(&mut fx, 2536, 1, pc, pc);
        fx.t.advance(1).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp), Ok(500));
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Apply { .. })));
    }

    /// The buff end removes a "Stone" from another source.
    #[test]
    fn fortress_circle_seq_end_removes_foreign_stone() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let skill = Some(lumeris_db::skill::Skill { level: 1, ..Default::default() });
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(&mut fx.t.w, pc, default_buff(skill.clone(), "FortressCircleSEQ", 6000, 6000, beh));
        let b = stone(&mut fx.t.w, skill, pc, 14000);
        additions::apply(&mut fx.t.w, pc, b);
        let had = additions::has(&fx.t.w, pc, "Stone");
        additions::remove(&mut fx.t.w, pc, "FortressCircleSEQ");
        assert!(!had || !additions::has(&fx.t.w, pc, "Stone"));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.buff.test(BuffFlag::Stone)), Ok(false));
    }
}
