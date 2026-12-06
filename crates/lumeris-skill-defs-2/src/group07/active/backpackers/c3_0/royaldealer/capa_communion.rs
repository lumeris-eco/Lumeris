//! Royal Dealer skill CAPA Communion: raises the carry capacity (`payl_item`) of the caster's party.
//! Registered ids: 3361.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::buff;
use crate::group07::active::backpackers::c3_0::harvest::capa_communion::{capa_end, capa_start, party_targets, party_try_cast};

/// -12 without a party.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    party_try_cast(w, s)
}

/// Buff "CAPACommunion" 600000 ms on every online, living party member on the caster's map (same name as the Harvest
/// version, so one replaces the other). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in party_targets(w, s).unwrap_or_default() {
        additions::apply(w, act, buff(arg, "CAPACommunion", 600000, start, end));
    }
}

/// `payl_item += 200+60*lv`, then sets PaylUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    capa_start(w, a, c, BuffFlag::PaylUp3RD);
}

/// Removes the capacity bonus and clears PaylUp3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    capa_end(w, a, c, BuffFlag::PaylUp3RD);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::entry;
    use crate::group07::active::backpackers::c3_0::harvest::capa_communion::tests::join_party;

    #[test]
    fn royal_capa_communion_try_cast_without_party() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(3361), fx.pc, fx.pc, 1), -12);
    }

    /// One member: CAPACommunion 600 s with PaylUp3RD; the Harvest cast after it replaces it (same name).
    #[test]
    fn royal_capa_communion_party_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        join_party(&mut fx);
        let pc = fx.pc;
        assert_eq!(fx.cast(entry(3361), pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "CAPACommunion".into(), target: pc, life: 600000 }]);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::PaylUp3RD)));
        assert_eq!(fx.cast(entry(3360), pc, pc, 1), 0);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !a.buff.test(BuffFlag::PaylUp3RD) && a.buff.test(BuffFlag::CAPAUp3RD)));
        fx.check_clean("3361");
    }
}
