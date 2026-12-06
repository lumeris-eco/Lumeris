//! Soul of Earth: a buff that raises DEF.
//! Registered ids: 2305.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 2] =
    [("SoulOfEarth_LDef", |s| &mut s.def_skill), ("SoulOfEarth_RDef", |s| &mut s.def_add_skill)];

/// -12 while `d` holds "DivineBarrier".
// a missing target is 0
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| additions::has(w, d, "DivineBarrier")) { -12 } else { 0 }
}

/// Gives `d` the "SoulOfEarth" buff for 60000 * lv ms. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 60000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "SoulOfEarth", life, life, beh));
}

/// Removes "EnergyShield"; def/def_add +7/20, 11/30, 15/40 at lv 1-3 (0/0 above); sets `DefRateUp` and `DefUp`,
/// then the buff-change broadcast.
// intentional: lv 4+ gives 0/0
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (l, r) = match c.skill.as_ref().map_or(0, |k| k.level) {
        1 => (7, 20),
        2 => (11, 30),
        3 => (15, 40),
        _ => (0, 0),
    };
    additions::remove(w, a, "EnergyShield");
    let [(k1, f1), (k2, f2)] = FIELDS;
    var_stat::start(w, a, c, &[(k1, f1, l), (k2, f2, r)]);
    set_flag(w, a, BuffFlag::DefRateUp, true);
    set_flag(w, a, BuffFlag::DefUp, true);
    bc(w, a);
}

/// Removes the bonuses and both flags, then the buff-change broadcast.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    set_flag(w, a, BuffFlag::DefRateUp, false);
    set_flag(w, a, BuffFlag::DefUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    fn def(fx: &SkillFixture, k: ActorKey) -> Option<(i16, i16)> {
        fx.t.w.actor(k).map(|a| (a.status.def_skill, a.status.def_add_skill)).ok()
    }

    /// lv 2 on the partner: 120000 ms, +11/+30, reverted.
    #[tokio::test(start_paused = true)]
    async fn soul_of_earth_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, partner) = (fx.pc, fx.partner);
        assert_eq!(cast(&mut fx, 2305, pc, partner, 2).0, 0);
        assert_eq!(fx.trace(), [apply("SoulOfEarth", partner, 120000), Tr::Remove { name: "EnergyShield".into() }]);
        assert_eq!(def(&fx, partner), Some((11, 30)));
        fx.t.advance(120_001).await;
        assert_eq!(def(&fx, partner), Some((0, 0)));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2305");
    }

    /// The cast check gives -12 under "DivineBarrier"; a missing target is 0.
    #[test]
    fn soul_of_earth_try_cast() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let b = default_buff(None, "DivineBarrier", 10000, 10000, FnBehavior::default());
        additions::apply(&mut fx.t.w, pc, b);
        assert_eq!(cast(&mut fx, 2305, pc, pc, 1).0, -12);
        let mut a = arg(&fx, 2305, 1, pc, pc);
        assert_eq!(try_cast(&mut fx.t.w, pc, None, &mut a), 0);
    }

    /// lv 4 adds nothing but still sets the flags.
    #[test]
    fn soul_of_earth_lv4_zero() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        cast(&mut fx, 2305, pc, pc, 4);
        assert_eq!(def(&fx, pc), Some((0, 0)));
        assert!(flag(&fx, pc, BuffFlag::DefUp));
    }
}
