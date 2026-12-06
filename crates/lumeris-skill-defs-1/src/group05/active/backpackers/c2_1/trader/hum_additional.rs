//! Trader skill 6402: pays gold so the human pet casts 6403.
//! Registered ids: 6402.

use lumeris_skill::prelude::*;

use super::hum_customary::pay_and_cast;

const MONEY: [i64; 6] = [0, 50, 80, 50, 120, 100];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Needs a HUMAN pet; the PC pays `MONEY[lv]` gold, then the pet casts 6403 at `d`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    // a level above 5 has no price entry: nothing happens
    let Some(&money) = MONEY.get(usize::from(lv)) else { return };
    pay_and_cast(w, s, d, lv, money, 6403);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// Without a pet no gold is taken.
    #[test]
    fn hum_additional_without_pet() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let gold = fx.t.w.pc(pc).map(|p| p.gold()).ok();
        assert_eq!(cast(&mut fx, 6402, pc, mob, 1).0, 0);
        assert_eq!(fx.t.w.pc(pc).map(|p| p.gold()).ok(), gold);
        assert!(fx.trace().is_empty());
        fx.check_clean("6402 lv1");
    }
}
