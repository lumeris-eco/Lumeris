//! Magic Barrier (Sorcerer): raises magic defence of the allies around the caster.
//! Registered ids: 3276.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::{area, default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 2] = [("MDef", |s| &mut s.mdef_skill), ("MDefAdd", |s| &mut s.mdef_add_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `life = 60000 + 120000 * lv`; every actor within 250 of the caster (itself included) that is no valid attack
/// target loses "DivineBarrier", gets the "MagicBarrier" buff for `life` ms and show-effect 5169. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 60000 + 120000 * i32::from(lv);
    for act in area::area(w, s, 250, true) {
        if !check_valid_attack_target(w, s, act) {
            additions::remove(w, act, "DivineBarrier");
            let b = default_buff(arg.skill.clone(), "MagicBarrier", life, life, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
            additions::apply(w, act, b);
            send_effect(w, act, 5169);
        }
    }
}

/// Magic Shield level of `a`: a PC knowing Magic Shield (3114) as a main or dual-job skill gets the higher of both
/// levels, another PC 1, a non-PC 0.
fn level_3114(w: &World, a: ActorKey) -> i32 {
    let Ok(pc) = w.pc(a) else { return 0 };
    let main = pc.skills.get(&3114).map(|s| i32::from(s.level));
    let dual = pc.dual_job_skills.iter().find(|s| s.id() == 3114).map(|s| i32::from(s.level));
    if main.is_none() && dual.is_none() { 1 } else { dual.unwrap_or(0).max(main.unwrap_or(0)) }
}

/// mdef +{4,8,12,16,20}, mdef_add +{5,10,10,15,15} by the target's Magic Shield level, sets `MagicDefUp` and
/// `MagicDefRateUp`, BUFF_CHANGE.
// intentional: keyed on the target's skill 3114, not this skill's level, as the client shows it
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (mdef, add) = match level_3114(w, a) {
        1 => (4, 5),
        2 => (8, 10),
        3 => (12, 10),
        4 => (16, 15),
        5 => (20, 15),
        _ => (0, 0),
    };
    let [(k1, f1), (k2, f2)] = FIELDS;
    var_stat::start(w, a, c, &[(k1, f1, mdef), (k2, f2, add)]);
    set_flag(w, a, BuffFlag::MagicDefUp, true);
    set_flag(w, a, BuffFlag::MagicDefRateUp, true);
    bc(w, a);
}

/// Reverts the stat changes, clears both flags, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    set_flag(w, a, BuffFlag::MagicDefUp, false);
    set_flag(w, a, BuffFlag::MagicDefRateUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    fn mdef(fx: &SkillFixture, k: ActorKey) -> (i16, i16) {
        fx.t.w.actor(k).map(|a| (a.status.mdef_skill, a.status.mdef_add_skill)).unwrap_or_default()
    }

    /// lv 2: 300000 ms on the PC and the partner; the PC without skill 3114 gets level 1 values (+4/+5), the partner
    /// (non-PC) 0 but the flags.
    #[tokio::test(start_paused = true)]
    async fn magic_barrier_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, partner) = (fx.pc, fx.partner);
        assert_eq!(cast(&mut fx, 3276, pc, pc, 2).0, 0);
        let tr = fx.trace();
        assert!(tr.contains(&apply("MagicBarrier", pc, 300000)));
        assert!(tr.contains(&apply("MagicBarrier", partner, 300000)));
        assert!(fx.rng_args().is_empty());
        assert_eq!(mdef(&fx, partner), (0, 0));
        assert!(flag(&fx, partner, BuffFlag::MagicDefUp));
        assert_eq!(level_3114(&fx.t.w, pc), 1);
        fx.t.advance(300_001).await;
        assert!(!flag(&fx, partner, BuffFlag::MagicDefUp));
        fx.check_clean("3276");
    }

    /// The values follow the target's Magic Shield level (main 3 here), not this skill's level.
    #[test]
    fn magic_barrier_uses_target_skill_3114() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            let sk = lumeris_db::skill::Skill { level: 3, ..Default::default() };
            p.skills.insert(3114, sk);
        }
        assert_eq!(level_3114(&fx.t.w, pc), 3);
        assert_eq!(level_3114(&fx.t.w, fx.partner), 0);
    }
}
