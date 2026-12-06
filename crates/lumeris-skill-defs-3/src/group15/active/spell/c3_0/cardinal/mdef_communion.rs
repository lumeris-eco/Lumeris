//! MDEF Communion: a magic-defence buff for the party members on the caster's map.
//! Registered ids: 3356.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{communion_try_cast, lv_index};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::{bc, communion_proc, flag};

/// Needs a party (`communion_try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    communion_try_cast(w, s)
}

/// `communion_proc` for every member in the caster's party. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    communion_proc(w, s, arg, "MDEFCommunion", |id, own| id == own, beh);
}

/// `mdef_add_skill += 120 + 36 * lv` (kept in a variable) and sets MagicDefUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 120 + 36 * i32::try_from(lv_index(c)).unwrap_or(0);
    c.set_var("MDEFCommunion", v);
    add(w, a, |s| &mut s.mdef_add_skill, v);
    flag(w, a, BuffFlag::MagicDefUp3RD, true);
    bc(w, a, true);
}

/// Takes the stored bonus back off `mdef_add_skill` and clears MagicDefUp3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.mdef_add_skill, c.var("MDEFCommunion").wrapping_neg());
    flag(w, a, BuffFlag::MagicDefUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    #[test]
    fn mdef_communion_try_cast_needs_a_party() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3356, 1, pc, pc), -12);
        party(&mut fx);
        assert_eq!(tc(&mut fx, 3356, 1, pc, pc), 0);
    }

    /// lv 2: +192 mdef_add for 600 s; reverted on removal; no draw.
    #[test]
    fn mdef_communion_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        party(&mut fx);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3356, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MDEFCommunion".into(), target: pc, life: 600_000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.mdef_add_skill).ok(), Some(192));
        additions::remove(fx.w(), pc, "MDEFCommunion");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.mdef_add_skill).ok(), Some(0));
        fx.check_clean("3356");
    }
}
