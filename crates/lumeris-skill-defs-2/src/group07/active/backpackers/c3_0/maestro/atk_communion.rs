//! Maestro skill ATK Communion: raises the max ATK of the caster's party.
//! Registered ids: 3353.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff, flag_bc, level};
use crate::group07::active::backpackers::c3_0::harvest::capa_communion::{party_targets, party_try_cast};
use crate::group07::active::backpackers::c3_0::maestro::weapon_atk_up::ATK6;

/// -12 without a party.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    party_try_cast(w, s)
}

/// Buff "ATKCommunion" 600000 ms on every online, living party member on the caster's map. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in party_targets(w, s).unwrap_or_default() {
        additions::apply(w, act, buff(arg, "ATKCommunion", 600000, start, end));
    }
}

/// `max_atk1..3_skill += 120+36*lv`, then sets AtkUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 120 + 36 * i32::from(level(c));
    c.set_var("ATKCommunion", v);
    for f in &ATK6[..3] {
        add16(w, a, *f, v);
    }
    flag_bc(w, a, BuffFlag::AtkUp3RD, true, true);
}

/// Takes the bonus back off and clears AtkUp3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("ATKCommunion");
    for f in &ATK6[..3] {
        add16(w, a, *f, -v);
    }
    flag_bc(w, a, BuffFlag::AtkUp3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::entry;
    use crate::group07::active::backpackers::c3_0::harvest::capa_communion::tests::join_party;

    #[test]
    fn atk_communion_try_cast_without_party() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(3353), fx.pc, fx.pc, 1), -12);
    }

    #[test]
    fn atk_communion_party_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        join_party(&mut fx);
        let pc = fx.pc;
        assert_eq!(fx.cast(entry(3353), pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ATKCommunion".into(), target: pc, life: 600000 }]);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::AtkUp3RD)));
        fx.check_clean("3353");
    }
}
