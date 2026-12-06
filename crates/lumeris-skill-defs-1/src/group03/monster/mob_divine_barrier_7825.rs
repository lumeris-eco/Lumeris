//! Monster skill 7825: a defence buff for allied mobs around the caster.
//! Registered ids: 7825.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, show_effect_by_actor};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{area, default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 4] = [
    ("DivineBarrier_LDef", |s| &mut s.def_skill),
    ("DivineBarrier_RDef", |s| &mut s.def_add_skill),
    ("DivineBarrier_LMDef", |s| &mut s.mdef_skill),
    ("DivineBarrier_RMDef", |s| &mut s.mdef_add_skill),
];

const FLAGS: [BuffFlag; 4] = [BuffFlag::DefUp, BuffFlag::DefRateUp, BuffFlag::MagicDefUp, BuffFlag::MagicDefRateUp];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Removes SoulOfEarth, SoulOfWater, MagicBarrier and EnergyBarrier from `d`; every mob within 100 of the caster
/// (caster included) that is not a valid attack target gets the "MobDivineBarrier" buff for 110000 + 15000*lv ms,
/// then effect 4019 is shown on it. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // each named addition is removed only when present
    for n in ["SoulOfEarth", "SoulOfWater", "MagicBarrier", "EnergyBarrier"] {
        if additions::has(w, d, n) {
            additions::remove(w, d, n);
        }
    }
    let lifetime = 110000 + 15000 * i32::from(lv);
    for act in area::area(w, s, 100, true) {
        if w.resolve(act).is_some_and(|a| a.actor.actor_type() == ActorType::Mob) && !check_valid_attack_target(w, s, act) {
            let b = default_buff(arg.skill.clone(), "MobDivineBarrier", lifetime, lifetime, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
            additions::apply(w, act, b);
            show_effect_by_actor(w, act, 4019);
        }
    }
}

/// Level-table bonuses on def, def add, mdef and mdef add (levels outside 1-5 add 0), plus the four def flags.
/// `BuffChange` is broadcast without an effect argument; its handler does not read one.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = match c.skill.as_ref().map_or(0, |s| s.level) {
        1 => [5, 5, 5, 10],
        2 => [7, 10, 7, 15],
        3 => [9, 10, 12, 15],
        4 => [11, 15, 15, 20],
        5 => [15, 20, 25, 20],
        _ => [0; 4],
    };
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
    flags(w, a, true);
}

/// Reverts the bonuses and clears the four flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    flags(w, a, false);
}

fn flags(w: &mut World, a: ActorKey, on: bool) {
    let Ok(x) = w.actor_mut(a) else { return };
    for f in FLAGS {
        x.buff.set(f, on);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    fn defs(fx: &SkillFixture, k: ActorKey) -> [i16; 4] {
        fx.t.w.actor(k).map(|a| [a.status.def_skill, a.status.def_add_skill, a.status.mdef_skill, a.status.mdef_add_skill]).unwrap_or_default()
    }

    /// Mob casts lv 5 on the PC: d (the PC) loses MagicBarrier; only the caster mob is an ally (PC and partner are
    /// valid targets): buff 185000 ms with 15/20/25/20 and the four flags, reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn mob_divine_barrier_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        let skill = lumeris_db::skill::Skill { level: 5, ..Default::default() };
        let b = default_buff(Some(skill.clone()), "MagicBarrier", 100000, 100000, FnBehavior::default());
        fx.t.step(|w| additions::apply(w, pc, b));
        fx.trace();
        run_with(&mut fx, 7825, mob, pc, 5, |a| a.skill = Some(skill));
        assert!(fx.rng_args().is_empty());
        assert_eq!(
            fx.trace(),
            [Tr::Remove { name: "MagicBarrier".into() }, Tr::Apply { name: "MobDivineBarrier".into(), target: mob, life: 185000 }]
        );
        assert!(adds(&fx, pc).is_empty());
        assert_eq!(defs(&fx, mob), [15, 20, 25, 20]);
        assert!(FLAGS.iter().all(|&f| fx.t.w.actor(mob).is_ok_and(|a| a.buff.test(f))));
        fx.t.advance(185_001).await;
        assert_eq!(defs(&fx, mob), [0; 4]);
        assert!(FLAGS.iter().all(|&f| fx.t.w.actor(mob).is_ok_and(|a| !a.buff.test(f))));
        fx.check_clean("7825");
    }

    /// The level table rows 1-4 and an out-of-table level (0 everywhere).
    #[test]
    fn mob_divine_barrier_level_table() {
        for (lv, want) in [(1u8, [5, 5, 5, 10]), (2, [7, 10, 7, 15]), (3, [9, 10, 12, 15]), (4, [11, 15, 15, 20]), (6, [0; 4])] {
            let mut fx = SkillFixture::new();
            let (mob, pc) = (fx.mob, fx.pc);
            fx.script([]);
            run_with(&mut fx, 7825, mob, pc, lv, |a| a.skill = Some(lumeris_db::skill::Skill { level: lv, ..Default::default() }));
            assert_eq!(defs(&fx, mob), want, "lv {lv}");
        }
    }
}
