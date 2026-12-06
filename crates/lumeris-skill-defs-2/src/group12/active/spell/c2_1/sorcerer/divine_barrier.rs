//! Sorcerer skill 3300: Divine Barrier, a defence buff on the PCs, partners and pets around the caster.
//! Registered ids: 3300.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::kit::{area, var_stat};
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{buff, effect, flags_bc, level};

const KEYS: [(&str, var_stat::Field); 4] = [
    ("DivineBarrier_LDef", |s| &mut s.def_skill),
    ("DivineBarrier_RDef", |s| &mut s.def_add_skill),
    ("DivineBarrier_LMDef", |s| &mut s.mdef_skill),
    ("DivineBarrier_RMDef", |s| &mut s.mdef_add_skill),
];
const TABLE: [[i32; 4]; 6] = [[0, 0, 0, 0], [5, 5, 5, 10], [7, 10, 7, 15], [9, 10, 12, 15], [11, 15, 15, 20], [15, 20, 25, 20]];
const FLAGS: [BuffFlag; 4] = [BuffFlag::DefUp, BuffFlag::DefRateUp, BuffFlag::MagicDefUp, BuffFlag::MagicDefRateUp];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every PC (not possessing), partner and pet within 100 of the caster, itself included (no party filter), gets the
/// default buff "DivineBarrier" for `110000 + 15000 * lv` ms, then show-effect 4019 on itself.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 110_000 + 15_000 * i32::from(lv);
    for act in area::area(w, s, 100, true) {
        let ok = match w.resolve(act).map(|a| a.actor.actor_type()) {
            Some(ActorType::Pc) => w.pc(act).is_ok_and(|p| p.possession_target == 0),
            Some(ActorType::Partner | ActorType::Pet) => true,
            _ => false,
        };
        if ok {
            additions::apply(w, act, buff(arg, "DivineBarrier", life, start, end));
            effect(w, act, act, 4019);
        }
    }
}

/// Ends "SoulOfEarth", "SoulOfWater", "MagicBarrier" and "EnergyBarrier", then adds DEF/DEF+/MDEF/MDEF+ by level (0
/// outside 1..5).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let row = TABLE.get(usize::from(level(c))).copied().unwrap_or_default();
    for n in ["SoulOfEarth", "SoulOfWater", "MagicBarrier", "EnergyBarrier"] {
        if additions::has(w, a, n) {
            additions::end_only(w, a, n);
        }
    }
    let list: Vec<_> = KEYS.iter().zip(row).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
    flags_bc(w, a, &FLAGS, true);
}

/// Reverts the four values and clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &KEYS);
    flags_bc(w, a, &FLAGS, false);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    fn defs(fx: &SkillFixture, k: ActorKey) -> (i16, i16, i16, i16) {
        fx.t.w.actor(k).map(|a| (a.status.def_skill, a.status.def_add_skill, a.status.mdef_skill, a.status.mdef_add_skill)).unwrap_or_default()
    }

    /// lv 5: the PC and the partner (the mob is skipped) get 185000 ms of 15/20/25/20; a held SoulOfWater ends.
    #[tokio::test(start_paused = true)]
    async fn divine_barrier_lv5_trace() {
        let mut fx = SkillFixture::new();
        let (pc, pa, mob) = (fx.pc, fx.partner, fx.mob);
        additions::apply(&mut fx.t.w, pc, concrete::default_buff(None, "SoulOfWater", 100_000));
        fx.trace();
        fx.script([]);
        assert_eq!(tc(&mut fx, 3300, 5, pc, Some(pc)), 0);
        run(&mut fx, 3300, 5, pc, pc);
        assert!(fx.rng_args().is_empty());
        let tr = fx.trace();
        assert!(tr.contains(&apply("DivineBarrier", pc, 185_000)) && tr.contains(&apply("DivineBarrier", pa, 185_000)));
        assert!(!tr.iter().any(|t| matches!(t, Tr::Apply { target, .. } if *target == mob)));
        assert!(!additions::has(&fx.t.w, pc, "SoulOfWater"));
        assert_eq!(defs(&fx, pc), (15, 20, 25, 20));
        fx.t.advance(185_001).await;
        assert_eq!(defs(&fx, pc), (0, 0, 0, 0));
        assert_eq!(defs(&fx, pa), (0, 0, 0, 0));
    }

    /// A possessing PC is skipped.
    #[test]
    fn divine_barrier_skips_possessing_pc() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.w.pc_mut(pc).expect("pc").possession_target = 7;
        run(&mut fx, 3300, 1, pc, pc);
        assert!(!additions::has(&fx.t.w, pc, "DivineBarrier"));
    }
}
