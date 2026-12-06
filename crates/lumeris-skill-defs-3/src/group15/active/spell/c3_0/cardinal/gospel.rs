//! Gospel: a ground placement that heals the PCs around it and gives them the GospelBonus buff.
//! Registered ids: 3434.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::{ContainerType, ItemType};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::damage::{DefType, magic_attack_8};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, is_equipment_right};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::spatial::check_actor_skill_is_heal;
use lumeris_skill::kit::var_stat::Field;
use lumeris_skill::kit::{Ticker, area, default_buff, ground};
use lumeris_skill::kit::common::{lv_index, pos};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::{bc, flag, place, skill_in_range};

const FACTORS: [f32; 7] = [0.0, -0.8, -0.9, -0.7, -1.0, -1.1, -100.0];
// lv 6 (the top level in the skill data) reuses the lv 5 count, so its placement heals and then expires.
const COUNTS: [i32; 7] = [0, 5, 5, 16, 10, 13, 13];
const PERIODS: [i32; 7] = [0, 1000, 1000, 500, 1000, 800, 100];

fn skill_is_heal(w: &World, s: ActorKey, x: i16, y: i16, r: i16) -> bool {
    pos(w, s).is_some_and(|(map_id, _, _)| check_actor_skill_is_heal(w, map_id, x, y, r))
}

/// A placement (or a heal placement) within 300 of the cast cell → -17; a PC with no `ItemType::STRINGS` in the
/// right hand and an empty `ContainerType::RightHand2` → -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    if let Some((x, y)) = area::ground(w, s, arg)
        && (skill_in_range(w, s, x, y, 300) || skill_is_heal(w, s, x, y, 300))
    {
        return -17;
    }
    let ok = w.pc(s).is_err()
        || is_equipment_right(w, s, &[ItemType::STRINGS])
        || w.pc(s).is_ok_and(|p| !p.inventory.get_container(ContainerType::RightHand2).is_empty());
    if ok { 0 } else { -5 }
}

/// Does nothing over a heal placement; else places a skill actor at the cast cell and runs a ticker (first tick at
/// once, period `PERIODS[lv]` ms) for `COUNTS[lv]` ticks of holy magic at `FACTORS[lv]` + `cardinal_rank`;
/// GospelBonus lasts `60000 * lv` ms. No random draws here (see [`tick`]).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let l = usize::from(lv);
    let (Some(&f), Some(&count_max), Some(&period)) = (FACTORS.get(l), COUNTS.get(l), PERIODS.get(l)) else { return };
    let (Some((x, y)), Some((map_id, _, _))) = (area::ground(w, s, arg), pos(w, s)) else { return };
    if skill_is_heal(w, s, x, y, 300) {
        return;
    }
    let Some(placement) = place(w, s, arg, map_id, x, y) else { return };
    let factor = f + w.resolve(s).map_or(0.0, |a| a.actor.status.cardinal_rank);
    let st = Choir { s, placement, arg: arg.partial_clone(), count: 0, count_max, factor, lifetime: 60_000 * i32::from(lv) };
    Ticker::new("Activator", st, tick).start(w, 0, period);
}

struct Choir {
    s: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    count: i32,
    count_max: i32,
    factor: f32,
    lifetime: i32,
}

/// While ticks remain, every online PC within 200 of the placement that is not a valid attack target gets
/// GospelBonus when it has none and is healed (holy magic ignoring all defence); SKILL goes out from the placement.
/// Then the task stops and the placement is removed. Random draws: those of `magic_attack_8`, per tick.
fn tick(w: &mut World, st: &mut Choir, me: TaskId) -> HResult {
    if st.count < st.count_max {
        st.arg.affected_actors.clear();
        let mut list = Vec::new();
        for i in area::area(w, st.placement, 200, false) {
            if w.pc(i).is_ok_and(|p| p.online) && !check_valid_attack_target(w, st.s, i) {
                list.push(i);
                if !additions::has(w, i, "GospelBonus") {
                    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
                    let b = default_buff(st.arg.skill.clone(), "GospelBonus", st.lifetime, st.lifetime, beh);
                    additions::apply(w, i, b);
                }
            }
        }
        magic_attack_8(w, st.s, &list, &mut st.arg, DefType::IgnoreAll, Element::Holy, st.factor);
        ground::send_skill(w, st.placement, &st.arg, false);
        st.count += 1;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
    }
    Ok(())
}

const ATK: [(&str, Field); 8] = [
    ("GospelBonus_Max_ATK1", |s| &mut s.max_atk1_skill),
    ("GospelBonus_Max_ATK2", |s| &mut s.max_atk2_skill),
    ("GospelBonus_Max_ATK3", |s| &mut s.max_atk3_skill),
    ("GospelBonus_Min_ATK1", |s| &mut s.min_atk1_skill),
    ("GospelBonus_Min_ATK2", |s| &mut s.min_atk2_skill),
    ("GospelBonus_Min_ATK3", |s| &mut s.min_atk3_skill),
    ("GospelBonus_Max_MATK", |s| &mut s.max_matk_skill),
    ("GospelBonus_Min_MATK", |s| &mut s.min_matk_skill),
];
const DEF: [(&str, Field); 2] =
    [("GospelBonus_Def", |s| &mut s.def_add_skill), ("GospelBonus_MDef", |s| &mut s.mdef_add_skill)];
const POOL: [(&str, Field); 3] = [
    ("GospelBonusHP", |s| &mut s.hp_skill),
    ("GospelBonusMP", |s| &mut s.mp_skill),
    ("GospelBonusSP", |s| &mut s.sp_skill),
];
const FLAGS: [BuffFlag; 9] = [
    BuffFlag::MaxAtkUp,
    BuffFlag::MaxMagicAtkUp,
    BuffFlag::MinAtkUp,
    BuffFlag::MinMagicAtkUp,
    BuffFlag::MaxHPUp,
    BuffFlag::MaxSPUp,
    BuffFlag::MaxMPUp,
    BuffFlag::DefUp,
    BuffFlag::MagicDefUp,
];

/// HP/MP/SP skill parts + max * (10 + 5 * lv) / 100 (truncated to u32), atk1-3 and matk min/max + 30 + 30 * lv,
/// def/mdef add + 30 + 10 * lv, and the nine `FLAGS`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = i32::try_from(lv_index(c)).unwrap_or(0);
    let Some(max) = w.resolve(a).map(|x| [x.actor.max_hp, x.actor.max_mp, x.actor.max_sp]) else { return };
    let k = (10 + 5 * l) as f32 / 100.0;
    for ((key, f), m) in POOL.into_iter().zip(max) {
        let v = cast_u32_f32(m as f32 * k).cast_signed();
        c.set_var(key, v);
        add(w, a, f, v);
    }
    for (key, f) in ATK {
        c.set_var(key, 30 + 30 * l);
        add(w, a, f, 30 + 30 * l);
    }
    for (key, f) in DEF {
        c.set_var(key, 30 + 10 * l);
        add(w, a, f, 30 + 10 * l);
    }
    FLAGS.iter().for_each(|&f| flag(w, a, f, true));
    bc(w, a, true);
}

/// Takes every stored bonus back off and clears the nine `FLAGS`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    for (key, f) in POOL.into_iter().chain(ATK).chain(DEF) {
        add(w, a, f, c.var(key).wrapping_neg());
    }
    FLAGS.iter().for_each(|&f| flag(w, a, f, false));
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    fn arg_at_pc(fx: &SkillFixture, lv: u8) -> SkillArg {
        let mut arg = with_level(fx, 3434, lv, fx.pc, fx.pc);
        (arg.x, arg.y) = (228, 27); // the PC cell
        arg
    }

    #[test]
    fn gospel_try_cast_needs_strings() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut arg = arg_at_pc(&fx, 1);
        assert_eq!(fx.t.step(|w| try_cast(w, pc, Some(pc), &mut arg)), -5);
        let mob = fx.mob;
        assert_eq!(fx.t.step(|w| try_cast(w, mob, Some(pc), &mut arg)), 0);
    }

    /// lv 1 at the PC cell: the first tick (0 ms) heals the PC at -0.8 and gives GospelBonus for 60 s (+60 atk,
    /// +40 def); 5 ticks at 1000 ms, deleted at 5000 ms; a second cast over it does nothing.
    #[tokio::test(start_paused = true)]
    async fn gospel_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut arg = arg_at_pc(&fx, 1);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        // GospelBonus lands before the heal: matk 1+60..4+60
        fx.script([61, 0]);
        fx.t.advance(1).await;
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Apply { name: "GospelBonus".into(), target: pc, life: 60_000 });
        assert!(tr.contains(&Tr::Magic { n: 1, element: Element::Holy as u8, k: -0.8 }));
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.status.max_atk1_skill, a.status.def_add_skill)).ok(), Some((60, 40)));
        assert_eq!(fx.t.w.rng_test.args(), [(61, 64), (0, 6000)]);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        assert_eq!(placed(&fx).len(), 1, "no stacking over a heal placement");
        fx.t.w.rng_test.strict = false;
        fx.t.advance(4000).await;
        assert_eq!(placed(&fx).len(), 1);
        fx.t.advance(1000).await;
        assert!(placed(&fx).is_empty());
    }

    /// lv 6: 13 ticks of 100 ms, the placement deleted at 1300 ms.
    #[tokio::test(start_paused = true)]
    async fn gospel_lv6_expires() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = arg_at_pc(&fx, 6);
        fx.t.w.rng_test.strict = false;
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 6));
        fx.t.advance(1299).await;
        assert_eq!(placed(&fx).len(), 1);
        fx.t.advance(1).await;
        assert!(placed(&fx).is_empty());
    }
}
