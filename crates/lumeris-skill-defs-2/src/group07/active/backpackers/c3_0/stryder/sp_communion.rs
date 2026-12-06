//! Stryder skill SP Communion: raises the max SP of the caster's party.
//! Registered ids: 3352.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff, flag_bc, level};
use crate::group07::active::backpackers::c3_0::harvest::capa_communion::{party_targets, party_try_cast};

/// -12 without a party.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    party_try_cast(w, s)
}

/// Buff "SPCommunion" 600000 ms on every online, living party member on the caster's map. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in party_targets(w, s).unwrap_or_default() {
        additions::apply(w, act, buff(arg, "SPCommunion", 600000, start, end));
    }
}

/// `sp_skill += 400+120*lv`, then sets MaxSPUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 400 + 120 * i32::from(level(c));
    c.set_var("SPCommunion", v);
    add16(w, a, |s| &mut s.sp_skill, v);
    flag_bc(w, a, BuffFlag::MaxSPUp3RD, true, true);
}

/// Takes the SP bonus back off and clears MaxSPUp3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add16(w, a, |s| &mut s.sp_skill, -c.var("SPCommunion"));
    flag_bc(w, a, BuffFlag::MaxSPUp3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{run, tc};
    use crate::group07::active::backpackers::c3_0::harvest::capa_communion::tests::join_party;

    #[test]
    fn sp_communion_try_cast_without_party() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3352, 1, pc, pc), -12);
    }

    /// lv 1, one member: SPCommunion 600 s, sp +520.
    #[tokio::test(start_paused = true)]
    async fn sp_communion_party_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        join_party(&mut fx);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3352, 1, pc, pc), 0);
        run(&mut fx, 3352, 1, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SPCommunion".into(), target: pc, life: 600000 }]);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.sp_skill == 520 && a.buff.test(BuffFlag::MaxSPUp3RD)));
        fx.t.advance(600_001).await;
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.sp_skill == 0 && !a.buff.test(BuffFlag::MaxSPUp3RD)));
        fx.check_clean("3352");
    }
}
