//! Merchant skill 703: lowers NPC shop buy prices.

use crate::group15::passive::advance_novice::joker::full_weapon_master::passive;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive `"BuyRateDown"`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, s, arg, "BuyRateDown", Some(start), Some(end));
}

/// Stores `BuyRate = -2 * lv` and adds it to `status.buy_rate` as i16 (NPC shop prices).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let rate = -2 * i32::try_from(lv_index(c)).unwrap_or(0);
    c.set_var("BuyRate", rate);
    add(w, a, |s| &mut s.buy_rate, rate);
}

/// Subtracts the stored `BuyRate` from `status.buy_rate` (as i16).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.buy_rate, c.var("BuyRate").wrapping_neg());
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 3: `buy_rate` -6, reverted on removal; no draw.
    #[test]
    fn buy_rate_down_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 703, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "BuyRateDown".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.buy_rate).ok(), Some(-6));
        additions::remove(fx.w(), pc, "BuyRateDown");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.buy_rate).ok(), Some(0));
        fx.check_clean("703");
    }
}
